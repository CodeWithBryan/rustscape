//! The live world (`rs09-server --world`, world::live) end to end.
//!
//! The world is started in-process exactly as `--world` starts it (the
//! native start-up over the pinned world data, the 600 ms worker, the saver
//! thread) behind the native transport (`runtime::Service`). Headless
//! clients use the native protocol code (`rs09_net::login::LoginPeer`, the
//! game frame decoder and the client-side player update decoder) over TCP:
//! a new character logs in, ticks, walks; a second character logs in and
//! each sees the other; both log out; their saves are in the saves directory
//! and the first character logs in again from its save.
//!
//! The login tick of the first character is compared, byte for byte and in
//! order, with the world-trace fixture's new-character login tick after the
//! entries of the calls this world answers as not ported (pinned below by
//! marker and count) are taken out of the original's list.
//!
//! Needs the pinned cache (`assets/cache`) and the world data
//! (`runs/startup-loaders-oracle/template`, or `RS09_STARTUP_WORLD`);
//! without them the test prints SKIPPED and checks nothing.
use rs09_net::{Chunk, Reader, Writer, login::LoginPeer};
use rs09_protocol::{
    game::{self, Direction, Frame, actions, ground, npcs, players, updates},
    login::{LoginRequest, RsaKey},
    profile::RS09_REVISION_530,
};
use rs09_server::{
    runtime::{Config, Service},
    world::live::{boot::Options, server},
};
use serde_json::Value;
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, atomic::Ordering},
    time::{Duration, Instant},
};
use tokio::time::timeout;

const TRACE: &str = include_str!("../../../fixtures/world-trace/trace.jsonl");
const ORIGINS: &str = include_str!("../../../fixtures/world-login/origins.jsonl");

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn inputs() -> Option<(PathBuf, PathBuf)> {
    let cache = std::env::var_os("RS09_CACHE")
        .map(PathBuf::from)
        .unwrap_or_else(|| root().join("assets/cache"));
    let data = std::env::var_os("RS09_STARTUP_WORLD")
        .map(PathBuf::from)
        .unwrap_or_else(|| root().join("runs/startup-loaders-oracle/template"));
    (cache.join("main_file_cache.dat2").exists()
        && data.join("worldprops/default.conf").exists()
        && data.join("data/configs/npc_spawns.json").exists())
    .then_some((cache, data))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// A headless client: the native login peer, then game frames.
struct Client {
    name: String,
    index: i32,
    reader: Reader,
    writer: Writer,
    decoder: game::Decoder,
    frames: Vec<Frame>,
    players: players::State,
    /// (frame number, update) of every player update decoded.
    updates: Vec<(usize, players::Update)>,
    /// Absolute coordinates of the last rebuild's scene base.
    base: Option<[i32; 3]>,
    closed: bool,
    /// The client-side NPC list from the NPC updates (32).
    npcs: npcs::State,
    npc_updates: usize,
    /// The client's ground item lists (the shared RT4 reducer), reset by
    /// each rebuild.
    ground: ground::State,
    /// Containers by id (93 inventory, 94 equipment): slot -> (id, amount).
    containers: HashMap<i32, std::collections::BTreeMap<i32, (i32, i32)>>,
    /// Skill packets: skill -> (level, experience), the last of each.
    skills: HashMap<i32, (i32, i32)>,
    /// Every skill packet in order: (frame number, skill, level).
    skill_log: Vec<(usize, i32, i32)>,
    /// Game messages (70) as text, with their frame numbers.
    messages: Vec<(usize, String)>,
    /// Hit marks in NPC update mask blocks: (NPC index, damage, type).
    npc_hits: Vec<(usize, i32, i32)>,
    /// Every NPC update mask block: (NPC index, mask).
    npc_masks: Vec<(usize, npcs::Mask)>,
    /// Projectiles (zone update 16 inside 230): (frame number, projectile).
    projectiles: Vec<(usize, updates::Projectile)>,
    /// Scenery changes in chunk updates (179 and 195 inside 230):
    /// (frame number, absolute tile, Some(id) added or None removed).
    loc_changes: Vec<(usize, [i32; 3], Option<i32>)>,
    /// Interfaces opened (server opcode 155): (frame number, interface id).
    opened: Vec<(usize, i32)>,
    /// The window mode sent at login is resizable (mode > 1).
    resizable: bool,
    /// Interface texts (171): (frame number, component pointer, text).
    texts: Vec<(usize, i32, String)>,
    /// Scenery updates (LocAdd 179 / LocDel 195, alone after a zone origin
    /// or inside 230): (frame number, added, absolute [x, y], shape, id).
    locs: Vec<(usize, bool, [i32; 2], i32, i32)>,
    /// The last zone origin (26/112), relative to the scene base.
    zone_origin: [i32; 2],
    /// BuildDynamicScene (214) frames: (frame number, each copied chunk's
    /// absolute [chunk x, chunk y, plane] -> its source [chunk x, chunk y,
    /// plane, rotation]).
    scenes: Vec<(usize, SceneChunks)>,
}

/// Item metadata for the ground reducer: the test reads lists, not piles.
struct NoMeta;
impl ground::Context for NoMeta {
    fn info(&mut self, _: &mut ground::State, _: i32) -> rs09_protocol::Result<ground::Info> {
        Ok(ground::Info {
            cost: 1,
            stackable: 0,
        })
    }
    fn height(
        &mut self,
        _: &mut ground::State,
        _: i32,
        _: i32,
        _: i32,
    ) -> rs09_protocol::Result<i32> {
        Ok(0)
    }
}

impl Client {
    /// A LocAdd or LocDel at a zone origin (relative to the scene base).
    fn loc(&mut self, n: usize, origin: [i32; 2], frame: &Frame) {
        let Some(base) = self.base else { return };
        let (added, x, y, shape, id) = match updates::ServerUpdate::decode(frame) {
            Ok(Some(updates::ServerUpdate::LocAdd {
                x, y, shape, id, ..
            })) => (true, x, y, shape, id),
            Ok(Some(updates::ServerUpdate::LocDel { x, y, shape, .. })) => (false, x, y, shape, -1),
            _ => return,
        };
        let at = [base[0] + origin[0] + x, base[1] + origin[1] + y];
        self.locs.push((n, added, at, shape, id));
    }
    async fn login(address: std::net::SocketAddr, name: &str) -> (i32, Option<Client>) {
        Self::login_as(address, name, false).await
    }

    /// A login with the reconnect operation (18) when `reconnect` is set.
    async fn login_as(
        address: std::net::SocketAddr,
        name: &str,
        reconnect: bool,
    ) -> (i32, Option<Client>) {
        Self::login_with(address, name, reconnect, 2).await
    }

    /// A login with the client's window mode (1 fixed, 2 resizable: the
    /// server's `isResizable` is `windowMode > 1`).
    async fn login_with(
        address: std::net::SocketAddr,
        name: &str,
        reconnect: bool,
        window_mode: u8,
    ) -> (i32, Option<Client>) {
        let mut peer = LoginPeer::connect(address, false, name.as_bytes())
            .await
            .expect("login handshake");
        let reply = peer
            .submit(
                LoginRequest {
                    username: name.as_bytes(),
                    password: b"livetest",
                    window_mode: window_mode.into(),
                    screen_width: 765,
                    screen_height: 503,
                    reconnect,
                    ..LoginRequest::default()
                },
                RS09_REVISION_530,
                &RsaKey::reference_public(),
            )
            .await
            .expect("login reply");
        if reply.code != 2 {
            return (reply.code as i32, None);
        }
        let index = reply.world.as_ref().expect("a world reply").player_index as i32;
        let (reader, writer, pending) = peer.into_transport();
        let mut decoder = game::Decoder::new(Direction::ServerToClient, 1 << 20, 65535);
        decoder.push(&pending).unwrap();
        (
            2,
            Some(Client {
                name: name.into(),
                index,
                reader,
                writer,
                decoder,
                frames: Vec::new(),
                players: players::State::new(0, 0),
                updates: Vec::new(),
                base: None,
                closed: false,
                npcs: npcs::State::default(),
                npc_updates: 0,
                ground: ground::State::default(),
                containers: HashMap::new(),
                skills: HashMap::new(),
                skill_log: Vec::new(),
                messages: Vec::new(),
                npc_hits: Vec::new(),
                npc_masks: Vec::new(),
                projectiles: Vec::new(),
                loc_changes: Vec::new(),
                opened: Vec::new(),
                resizable: window_mode > 1,
                texts: Vec::new(),
                locs: Vec::new(),
                zone_origin: [0, 0],
                scenes: Vec::new(),
            }),
        )
    }

    /// The ground items the client holds on an absolute tile.
    fn ground_ids(&self, at: [i32; 3]) -> Vec<i32> {
        let Some(base) = self.base else {
            return vec![];
        };
        let tile = ground::Tile {
            plane: at[2],
            x: at[0] - base[0],
            y: at[1] - base[1],
        };
        self.ground
            .stack(tile)
            .ok()
            .flatten()
            .map(|s| s.items().iter().map(|i| i.get().id).collect())
            .unwrap_or_default()
    }
    fn slot_of(&self, container: i32, id: i32) -> Option<i32> {
        self.containers
            .get(&container)?
            .iter()
            .find(|(_, (i, _))| *i == id)
            .map(|(s, _)| *s)
    }

    fn take_frames(&mut self) {
        while let Some(frame) = self.decoder.next_frame().expect("a server frame") {
            let n = self.frames.len();
            match frame.opcode {
                214 => {
                    let (base, local, chunks) = dynamic_scene(&frame.payload);
                    self.base = Some(base);
                    self.players = players::State::new(local[0], local[1]);
                    self.ground = ground::State::default();
                    self.ground.plane = base[2];
                    self.ground.self_id = self.index;
                    self.scenes.push((n, chunks));
                }
                162 => {
                    let (base, local) = rebuild_base(&frame.payload);
                    self.base = Some(base);
                    self.players = players::State::new(local[0], local[1]);
                    self.ground = ground::State::default();
                    self.ground.plane = base[2];
                    self.ground.self_id = self.index;
                }
                225 => {
                    let update = self
                        .players
                        .decode_frame(&frame, n as i32)
                        .unwrap_or_else(|e| panic!("{}: player update {n}: {e:?}", self.name));
                    self.updates.push((n, update));
                }
                32 => {
                    let tile = self.players.self_player().tile();
                    // Only this update's mask blocks count as hits.
                    for npc in self.npcs.actors.values_mut() {
                        npc.last_mask = Default::default();
                    }
                    self.npcs
                        .decode(&frame, tile, n as i32)
                        .unwrap_or_else(|e| panic!("{}: NPC update {n}: {e:?}", self.name));
                    self.npc_updates += 1;
                    for (index, npc) in &self.npcs.actors {
                        if npc.last_seen != n as i32 {
                            continue;
                        }
                        for hit in [&npc.last_mask.primary, &npc.last_mask.secondary]
                            .into_iter()
                            .flatten()
                        {
                            self.npc_hits.push((*index, hit.damage, hit.kind));
                        }
                        if npc.last_mask.flags != 0 {
                            self.npc_masks.push((*index, npc.last_mask.clone()));
                        }
                    }
                }
                _ => {
                    if frame.opcode == 155 && frame.payload.len() == 9 {
                        let id =
                            i32::from(u16::from_be_bytes([frame.payload[7], frame.payload[8]]));
                        self.opened.push((n, id));
                    }
                    match updates::ServerUpdate::decode(&frame) {
                        Ok(Some(updates::ServerUpdate::ZoneOrigin { x, y, .. })) => {
                            self.zone_origin = [x, y];
                        }
                        Ok(Some(updates::ServerUpdate::ZoneEnclosed { x, y, frames })) => {
                            for child in &frames {
                                self.loc(n, [x, y], child);
                            }
                        }
                        _ => self.loc(n, self.zone_origin, &frame),
                    }
                    if frame.opcode == 230
                        && let Ok(Some(updates::ServerUpdate::ZoneEnclosed { frames, .. })) =
                            updates::ServerUpdate::decode(&frame)
                    {
                        for child in frames.iter().filter(|f| f.opcode == 16) {
                            let projectile = updates::Projectile::decode(child)
                                .unwrap_or_else(|e| panic!("{}: projectile {n}: {e:?}", self.name));
                            self.projectiles.push((n, projectile));
                        }
                        if let (
                            Some(base),
                            Ok(Some(updates::ServerUpdate::ZoneEnclosed { x: zx, y: zy, .. })),
                        ) = (self.base, updates::ServerUpdate::decode(&frame))
                        {
                            for child in frames.iter().filter(|f| matches!(f.opcode, 179 | 195)) {
                                let at =
                                    |x: i32, y: i32| [base[0] + zx + x, base[1] + zy + y, base[2]];
                                match updates::ServerUpdate::decode(child) {
                                    Ok(Some(updates::ServerUpdate::LocAdd {
                                        x, y, id, ..
                                    })) => self.loc_changes.push((n, at(x, y), Some(id))),
                                    Ok(Some(updates::ServerUpdate::LocDel { x, y, .. })) => {
                                        self.loc_changes.push((n, at(x, y), None))
                                    }
                                    other => panic!("{}: loc update {n}: {other:?}", self.name),
                                }
                            }
                        }
                    }
                    if self.base.is_some() {
                        self.ground
                            .apply_frame(&frame, &mut NoMeta)
                            .unwrap_or_else(|e| panic!("{}: ground frame {n}: {e:?}", self.name));
                    }
                    match updates::ServerUpdate::decode(&frame) {
                        Ok(Some(updates::ServerUpdate::InventoryFull {
                            container, items, ..
                        })) => {
                            let slots = self.containers.entry(container).or_default();
                            slots.clear();
                            for (slot, item) in items.iter().enumerate() {
                                if item.id >= 0 && item.amount > 0 {
                                    slots.insert(slot as i32, (item.id, item.amount));
                                }
                            }
                        }
                        Ok(Some(updates::ServerUpdate::InventoryPartial {
                            container,
                            slots,
                            ..
                        })) => {
                            let held = self.containers.entry(container).or_default();
                            for update in slots {
                                if update.item.id >= 0 && update.item.amount > 0 {
                                    held.insert(update.slot, (update.item.id, update.item.amount));
                                } else {
                                    held.remove(&update.slot);
                                }
                            }
                        }
                        Ok(Some(updates::ServerUpdate::Skill {
                            skill,
                            boosted,
                            experience,
                        })) => {
                            self.skills.insert(skill, (boosted, experience));
                            self.skill_log.push((n, skill, boosted));
                        }
                        Ok(Some(updates::ServerUpdate::InterfaceText {
                            pointer, text, ..
                        })) => {
                            self.texts.push((
                                n,
                                pointer,
                                String::from_utf8_lossy(&text).into_owned(),
                            ));
                        }
                        Ok(Some(updates::ServerUpdate::GameMessage(text))) => {
                            self.messages
                                .push((n, String::from_utf8_lossy(&text).into_owned()));
                        }
                        _ => {}
                    }
                }
            }
            self.frames.push(frame);
        }
    }

    /// Reads for `duration`.
    async fn pump(&mut self, duration: Duration) {
        let end = Instant::now() + duration;
        self.take_frames();
        while !self.closed {
            let Some(left) = end.checked_duration_since(Instant::now()) else {
                break;
            };
            match timeout(left, self.reader.read()).await {
                Err(_) => break,
                Ok(Ok(Chunk::Binary(bytes))) => {
                    self.decoder.push(&bytes).unwrap();
                    self.take_frames();
                }
                Ok(_) => self.closed = true,
            }
        }
    }

    /// Reads until `done` holds, or panics after `limit`.
    async fn until(&mut self, limit: Duration, what: &str, done: impl Fn(&Client) -> bool) {
        let end = Instant::now() + limit;
        while !done(self) {
            assert!(
                Instant::now() < end,
                "{}: timed out waiting for {what} (inventory {:?}, last messages {:?})",
                self.name,
                self.containers.get(&93),
                &self.messages[self.messages.len().saturating_sub(5)..]
            );
            self.pump(Duration::from_millis(200)).await;
        }
    }

    /// [`Client::until`] for long waits: a PING (93) every five seconds, as
    /// the client sends one, so the 20-second ping timeout does not log it out.
    async fn until_pinging(&mut self, limit: Duration, what: &str, done: impl Fn(&Client) -> bool) {
        let end = Instant::now() + limit;
        let mut ping = Instant::now();
        while !done(self) {
            assert!(
                Instant::now() < end && !self.closed,
                "{}: timed out waiting for {what} (closed: {}, at {:?} plane {}, last messages {:?}, last texts {:?})",
                self.name,
                self.closed,
                self.base.map(|_| self.position()),
                self.players.plane,
                &self.messages[self.messages.len().saturating_sub(5)..],
                &self.texts[self.texts.len().saturating_sub(5)..]
            );
            if ping.elapsed() > Duration::from_secs(5) {
                self.send(frame(93, &[])).await;
                ping = Instant::now();
            }
            self.pump(Duration::from_millis(200)).await;
        }
    }

    /// [`Client::pump`] inside a long wait: a PING (93) first when five
    /// seconds passed since `ping`, as the client sends one, so the server's
    /// 20-second ping timeout does not close the session mid-wait.
    async fn pump_pinging(&mut self, ping: &mut Instant, duration: Duration) {
        if ping.elapsed() > Duration::from_secs(5) {
            self.send(frame(93, &[])).await;
            *ping = Instant::now();
        }
        self.pump(duration).await;
    }

    async fn send(&mut self, frame: Frame) {
        let mut wire = vec![];
        frame
            .write(Direction::ClientToServer, None, &mut wire)
            .unwrap();
        self.writer.write(bytes::Bytes::from(wire)).await.unwrap();
    }

    /// The last appearance block received for the player at `index`.
    fn appearance_of(&self, index: i32) -> Option<&players::RawAppearance> {
        self.updates
            .iter()
            .flat_map(|(_, u)| &u.extended)
            .filter(|e| e.index == index as usize)
            .flat_map(|e| &e.fields)
            .filter_map(|f| match f {
                players::Field::Appearance { appearance, .. } => Some(appearance),
                _ => None,
            })
            .next_back()
    }

    /// The local tile the client's own player stands on, as the absolute
    /// world coordinates the rebuild's base gives.
    fn position(&self) -> [i32; 3] {
        let base = self.base.expect("a rebuild");
        let [x, y] = self.players.self_player().tile();
        [base[0] + x, base[1] + y, base[2]]
    }
}

/// UpdateSceneGraph (162): the absolute scene base and the local position.
fn rebuild_base(payload: &[u8]) -> ([i32; 3], [i32; 2]) {
    let p2add = |hi: u8, lo: u8| (i32::from(hi) << 8) | i32::from(lo.wrapping_sub(128));
    let local_x = p2add(payload[0], payload[1]);
    let tail = &payload[payload.len() - 7..];
    let z = i32::from(128u8.wrapping_sub(tail[0]));
    let chunk_x = (i32::from(tail[1]) << 8) | i32::from(tail[2]);
    let chunk_y = p2add(tail[3], tail[4]);
    let local_y = p2add(tail[5], tail[6]);
    (
        [(chunk_x - 6) * 8, (chunk_y - 6) * 8, z],
        [local_x, local_y],
    )
}

/// A dynamic scene's copied chunks: absolute [chunk x, chunk y, plane] ->
/// source [chunk x, chunk y, plane, rotation].
type SceneChunks = HashMap<[i32; 3], [i32; 4]>;

/// BuildDynamicScene (214): the absolute scene base, the local position
/// and the copied chunks of the 13 by 13 build area (absolute [chunk x,
/// chunk y, plane] -> source [chunk x, chunk y, plane, rotation]).
fn dynamic_scene(payload: &[u8]) -> ([i32; 3], [i32; 2], SceneChunks) {
    let ip2add = |lo: u8, hi: u8| (i32::from(hi) << 8) | i32::from(lo.wrapping_sub(128));
    let local_x = ip2add(payload[0], payload[1]);
    let zone_x = ip2add(payload[2], payload[3]);
    let plane = i32::from(128u8.wrapping_sub(payload[4]));
    let local_y = ip2add(payload[5], payload[6]);
    let tail = &payload[payload.len() - 2..];
    let zone_y = (i32::from(tail[0]) << 8) | i32::from(tail[1]);
    let mut position = 7 * 8;
    let mut bits = |n: usize| {
        let mut value = 0i32;
        for _ in 0..n {
            let bit = (payload[position / 8] >> (7 - position % 8)) & 1;
            value = (value << 1) | i32::from(bit);
            position += 1;
        }
        value
    };
    let mut chunks = HashMap::new();
    for z in 0..4 {
        for x in 0..13 {
            for y in 0..13 {
                if bits(1) == 1 {
                    let v = bits(26);
                    chunks.insert(
                        [zone_x - 6 + x, zone_y - 6 + y, z],
                        [
                            (v >> 14) & 0x3ff,
                            (v >> 3) & 0x7ff,
                            (v >> 24) & 3,
                            (v >> 1) & 3,
                        ],
                    );
                }
            }
        }
    }
    (
        [(zone_x - 6) * 8, (zone_y - 6) * 8, plane],
        [local_x, local_y],
        chunks,
    )
}

/// The original's entries of one session at the first tick it received
/// any, each with its call stack (None for entries written directly).
fn original_login_tick(scenario: &str, session: &str) -> Vec<(String, Option<Vec<String>>)> {
    let lines: Vec<Value> = ORIGINS
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let stacks: Vec<Vec<String>> =
        serde_json::from_value(lines.last().unwrap()["stacks"].clone()).unwrap();
    let mut origins: HashMap<i64, Value> = HashMap::new();
    let mut current = String::new();
    for line in &lines {
        match line["t"].as_str().unwrap() {
            "scenario" => current = line["name"].as_str().unwrap().to_owned(),
            "record" if current == scenario => {
                origins.insert(line["i"].as_i64().unwrap(), line["origins"].clone());
            }
            _ => {}
        }
    }
    let mut inside = false;
    for line in TRACE.lines() {
        let value: Value = serde_json::from_str(line).unwrap();
        if value["t"] == "scenario" {
            inside = value["name"] == scenario;
            continue;
        }
        if !inside || value["op"] != "tick" {
            continue;
        }
        let Some(entries) = value["out"][session].as_array() else {
            continue;
        };
        let origin = origins.get(&value["i"].as_i64().unwrap());
        return entries
            .iter()
            .enumerate()
            .map(|(n, e)| {
                (
                    e["hex"].as_str().unwrap().to_owned(),
                    origin
                        .and_then(|o| o[session][n].as_u64())
                        .map(|i| stacks[i as usize].clone()),
                )
            })
            .collect();
    }
    panic!("no login tick for {scenario} {session}")
}

/// The calls the live world answers as not ported whose original entries
/// are taken out before the comparison, with the number of entries each
/// removes from new-character's login tick.
/// Opcodes whose writers take `InterfaceManager.getPacketCount(1)`.
const COUNTER_OPCODES: [u8; 16] = [
    145, 155, 149, 21, 171, 165, 115, 36, 130, 73, 66, 132, 50, 119, 65, 69,
];

const NOT_PORTED_SEGMENTS: &[(&str, usize)] = &[
    ("CropCircleController.login", 1),
    ("FriendsListInterface.open", 2),
    // FamiliarManager.login is native (super::familiars of the live world):
    // its three varbits are compared with the rest.
    // syncronizeTab is native over the original's 66 registered quests
    // (world/live/quests.rs); the entries it does not write are those of
    // the content classes' getConfig and updateVarps overrides (named
    // skips): each segment entry is kept when it is, byte for byte, the next
    // native entry (QUEST_TAB_NATIVE of them), the rest are counted here.
    ("QuestRepository.syncronizeTab", QUEST_TAB_SKIPPED),
];
/// The quest tab's entries the native login writes: the points varp, then
/// a varp or varbit for each registered quest whose class does not override
/// getConfig, and the ported overrides' (WolfWhistle's varp 1178).
const QUEST_TAB_NATIVE: usize = 61;
/// The original's 104 quest tab entries less the native ones.
const QUEST_TAB_SKIPPED: usize = 104 - QUEST_TAB_NATIVE;

#[test]
fn live_world_logs_in_walks_shows_two_players_logs_out_and_saves() {
    let Some((cache, data)) = inputs() else {
        eprintln!(
            "SKIPPED: the live world needs assets/cache and runs/startup-loaders-oracle/template (or RS09_CACHE / RS09_STARTUP_WORLD)"
        );
        return;
    };
    let saves = std::env::temp_dir().join(format!("rs09-live-world-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&saves);
    let booted = Instant::now();
    let running = server::start(Options {
        data,
        cache: cache.clone(),
        saves: saves.clone(),
        verbose: std::env::var_os("RS09_LIVE_VERBOSE").is_some(),
        event_probe: vec![
            "probeone".into(),
            "probebank".into(),
            "probedark".into(),
            "everyday".into(),
        ],
        content_probe: Some(2342),
        quest_probe: true,
    })
    .expect("the live world boots");
    eprintln!(
        "booted in {} ms (start-up complete: {}, partial steps {:?}, {} NPCs)",
        booted.elapsed().as_millis(),
        running.boot.complete,
        running.boot.partial_steps,
        running.boot.npcs
    );
    let limits = rs09_cache::Limits::default();
    let catalog = Arc::new(
        rs09_server::catalog::Catalog::new(
            rs09_cache::store::Store::open(
                &cache,
                rs09_cache::store::StorageMode::Resident,
                limits,
            )
            .unwrap(),
            limits,
            1024,
            16 * 1024 * 1024,
        )
        .unwrap(),
    );
    let stats = running.stats.clone();
    let accounts = running.accounts.clone();
    let tokio = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .enable_all()
        .build()
        .unwrap();
    let service = Service::new(
        catalog,
        Config {
            authenticator: Some(running.authenticator.clone()),
            world: Some(running.gate.clone()),
            ..Config::default()
        },
        530,
    )
    .unwrap();
    // The scenarios' state machine is too large for the test thread's 2 MiB
    // stack in a debug build: drive it on a thread with a larger stack (and
    // boxed, so the future itself lives on the heap).
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .name("live_world drive".into())
            .stack_size(64 * 1024 * 1024)
            .spawn_scoped(scope, || {
                tokio.block_on(async {
                    let server = service
                        .start("127.0.0.1:0".parse().unwrap(), None)
                        .await
                        .unwrap();
                    let address = server.tcp;
                    Box::pin(drive(address, &saves, Some(&accounts), Some(&stats.logged))).await;
                    server.shutdown().await.unwrap();
                })
            })
            .unwrap()
            .join()
            .unwrap_or_else(|panic| std::panic::resume_unwind(panic));
    });
    let ticks = stats.ticks.load(Ordering::Relaxed);
    eprintln!(
        "ticks {ticks}: mean work {:.2} ms, max {:.2} ms, mean interval {:.1} ms, saves written {}",
        stats.mean_work_millis(),
        stats.max_work_micros.load(Ordering::Relaxed) as f64 / 1000.0,
        stats.mean_interval_millis(),
        stats.saves_written.load(Ordering::Relaxed)
    );
    assert!(ticks > 10);
    assert!(stats.mean_interval_millis() > 590.0 && stats.mean_interval_millis() < 700.0);
    running.stop();
    let _ = std::fs::remove_dir_all(&saves);
}

/// A copy of `from` with every file but `worldprops/default.conf` copied
/// as it is and that one edited by `edit`.
fn copy_world(from: &std::path::Path, to: &std::path::Path, edit: &dyn Fn(&str) -> String) {
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            std::fs::create_dir_all(&target).unwrap();
            copy_world(&entry.path(), &target, edit);
        } else if entry.file_name() == "default.conf" {
            let text = std::fs::read_to_string(entry.path()).unwrap();
            std::fs::write(&target, edit(&text)).unwrap();
        } else {
            std::fs::copy(entry.path(), &target).unwrap();
        }
    }
}

/// `Command.attemptHandling` outside dev mode: the world data with
/// `dev = false` (GameSettings.isDevMode) and `player_commands = false`
/// (ServerConstants.PLAYER_COMMANDS, as shipped). A regular player
/// (account rights 0) sends `::item 995 5`: nothing is run and nothing is
/// said (the original answers only "bank" with the silly chat when player
/// commands are off), while an unknown name still answers "command not
/// found" (the legacy PLAYER set is valid for everyone). An administrator's
/// `::item 995 5` in the same world runs.
#[test]
fn live_world_commands_refuse_a_regular_player_outside_dev_mode() {
    let Some((cache, data)) = inputs() else {
        eprintln!(
            "SKIPPED: the live world needs assets/cache and runs/startup-loaders-oracle/template (or RS09_CACHE / RS09_STARTUP_WORLD)"
        );
        return;
    };
    let root = std::env::temp_dir().join(format!("rs09-live-commands-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let world = root.join("data");
    let saves = root.join("saves");
    std::fs::create_dir_all(&world).unwrap();
    copy_world(&data, &world, &|text| {
        let text: String = text
            .lines()
            .map(|line| {
                let key = line.split('=').next().unwrap_or_default().trim();
                match key {
                    "dev" => "dev = false".to_owned(),
                    "player_commands" => "player_commands = false".to_owned(),
                    _ => line.to_owned(),
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert!(text.contains("dev = false") && text.contains("player_commands = false"));
        text + "\n"
    });
    let running = server::start(Options {
        data: world,
        cache: cache.clone(),
        saves: saves.clone(),
        verbose: std::env::var_os("RS09_LIVE_VERBOSE").is_some(),
        event_probe: Vec::new(),
        content_probe: None,
        quest_probe: false,
    })
    .expect("the live world boots");
    let limits = rs09_cache::Limits::default();
    let catalog = Arc::new(
        rs09_server::catalog::Catalog::new(
            rs09_cache::store::Store::open(
                &cache,
                rs09_cache::store::StorageMode::Resident,
                limits,
            )
            .unwrap(),
            limits,
            1024,
            16 * 1024 * 1024,
        )
        .unwrap(),
    );
    let accounts = running.accounts.clone();
    let tokio = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .enable_all()
        .build()
        .unwrap();
    let service = Service::new(
        catalog,
        Config {
            authenticator: Some(running.authenticator.clone()),
            world: Some(running.gate.clone()),
            ..Config::default()
        },
        530,
    )
    .unwrap();
    tokio.block_on(async {
        let server = service
            .start("127.0.0.1:0".parse().unwrap(), None)
            .await
            .unwrap();
        let address = server.tcp;
        {
            let mut account = rs09_server::auth::account::UserAccountInfo::create_default(0);
            account.username = "cmdregular".into();
            account.rights = 0;
            accounts
                .store(account.shared())
                .expect("cmdregular's account");
        }
        let mut regular = enter(address, "cmdregular").await;
        let from = regular.messages.len();
        regular.send(command("item 995 5")).await;
        regular.pump(Duration::from_secs(3)).await;
        assert!(
            !regular
                .containers
                .get(&93)
                .is_some_and(|c| c.values().any(|&(id, _)| id == 995)),
            "a regular player's ::item is not run outside dev mode"
        );
        assert!(
            regular.messages[from..].is_empty(),
            "nothing is said: {:?}",
            &regular.messages[from..]
        );
        regular.send(command("nosuchcommand")).await;
        regular
            .until(Duration::from_secs(5), "command not found", |c| {
                c.messages[from..]
                    .iter()
                    .any(|(_, m)| m.contains("nosuchcommand: command not found"))
            })
            .await;
        let mut admin = enter(address, "cmdadmin").await;
        admin.send(command("item 995 5")).await;
        admin
            .until(Duration::from_secs(5), "an administrator's ::item", |c| {
                c.containers
                    .get(&93)
                    .is_some_and(|c| c.values().any(|&(id, n)| id == 995 && n == 5))
            })
            .await;
        regular.writer.close(1000, "logout").await.unwrap();
        admin.writer.close(1000, "logout").await.unwrap();
        tokio::time::sleep(Duration::from_secs(2)).await;
        server.shutdown().await.unwrap();
    });
    running.stop();
    let _ = std::fs::remove_dir_all(&root);
}

/// `world.wrap_long_dialogue_lines = false` restores the original: the
/// Woodsman tutor's Bronze axe line (`sendItemMessage(1351, one string)`)
/// goes out unsplit on the one-line item message 241, as in the original
/// (the shared world runs with the wrap on, its default: the `woodsman`
/// scenario). A world of its own, booted from a copy of the template with
/// the setting added under `[world]`.
#[test]
fn live_world_dialogue_line_wrap_off_sends_the_original_lines() {
    let Some((cache, data)) = inputs() else {
        eprintln!(
            "SKIPPED: the live world needs assets/cache and runs/startup-loaders-oracle/template (or RS09_CACHE / RS09_STARTUP_WORLD)"
        );
        return;
    };
    let root = std::env::temp_dir().join(format!("rs09-live-nowrap-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let world = root.join("data");
    let saves = root.join("saves");
    std::fs::create_dir_all(&world).unwrap();
    copy_world(&data, &world, &|text| {
        assert!(
            !text.contains("wrap_long_dialogue_lines"),
            "the template does not set the line wrap"
        );
        let text: String = text
            .lines()
            .map(|line| {
                if line.trim() == "[world]" {
                    format!(
                        "{line}
wrap_long_dialogue_lines = false
"
                    )
                } else {
                    format!(
                        "{line}
"
                    )
                }
            })
            .collect();
        assert!(text.contains("wrap_long_dialogue_lines = false"));
        text
    });
    let running = server::start(Options {
        data: world,
        cache: cache.clone(),
        saves: saves.clone(),
        verbose: std::env::var_os("RS09_LIVE_VERBOSE").is_some(),
        event_probe: Vec::new(),
        content_probe: None,
        quest_probe: false,
    })
    .expect("the live world boots with the line wrap off");
    let limits = rs09_cache::Limits::default();
    let catalog = Arc::new(
        rs09_server::catalog::Catalog::new(
            rs09_cache::store::Store::open(
                &cache,
                rs09_cache::store::StorageMode::Resident,
                limits,
            )
            .unwrap(),
            limits,
            1024,
            16 * 1024 * 1024,
        )
        .unwrap(),
    );
    let tokio = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .enable_all()
        .build()
        .unwrap();
    let service = Service::new(
        catalog,
        Config {
            authenticator: Some(running.authenticator.clone()),
            world: Some(running.gate.clone()),
            ..Config::default()
        },
        530,
    )
    .unwrap();
    tokio.block_on(async {
        let server = service
            .start("127.0.0.1:0".parse().unwrap(), None)
            .await
            .unwrap();
        let address = server.tcp;
        use Press::{Next, Pick, Talk};
        // near_npc copies traceone's save: a new traceone logs in and out.
        let players = saves.join("players");
        let (code, base) = Client::login(address, "traceone").await;
        assert_eq!(code, 2, "traceone's login");
        let mut base = base.unwrap();
        base.until(Duration::from_secs(10), "traceone's rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
        base.writer.close(1000, "logout").await.unwrap();
        let end = Instant::now() + Duration::from_secs(15);
        while !players.join("traceone.json").exists() {
            assert!(Instant::now() < end, "traceone's save was not written");
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
        let (mut one, npc) =
            near_npc(address, &saves, "nowrapone", [3231, 3244, 0], &[], |_| {}, 4906).await;
        let trees = "Tell me about different trees and axes.";
        converse(&mut one, npc, Talk, trees, 230).await;
        converse(&mut one, npc, Pick(trees), trees, 64).await;
        converse(&mut one, npc, Next, "Magic and other trees", 234).await;
        let from = one.texts.len();
        let whole = "Bronze axes are easy to get, simply go visit Bob in his shop in Lumbridge, or talk to me if you have mislaid yours.";
        converse(&mut one, npc, Pick("Axes"), whole, 241).await;
        assert_eq!(sent_lines(&one, from, 241, 4..5), [whole]);
        converse(
            &mut one,
            npc,
            Next,
            "can wield your woodcutting axe as a weapon",
            243,
        )
        .await;
        one.writer.close(1000, "logout").await.unwrap();
        tokio::time::sleep(Duration::from_secs(2)).await;
        server.shutdown().await.unwrap();
    });
    running.stop();
    let _ = std::fs::remove_dir_all(&root);
}

/// How the world is terminated in [`live_world_termination_saves_every_player`].
#[derive(Clone, Copy, Debug, PartialEq)]
enum Termination {
    /// A signal (Ctrl+C) through `server::await_termination`, as `run()`
    /// waits for one.
    Signal,
    /// `::shutdown` (`exitProcess`, the JVM's shutdown hook).
    Shutdown,
    /// `::update 4`: SystemUpdatePacket, then the updater's last pulse.
    Update,
}

/// The system manager's termination (`SystemShutdownHook` ->
/// `SystemManager.flag(TERMINATED)` -> `SystemTermination.terminate`), run
/// three ways in three worlds: a signal through `server::await_termination`
/// (`run()`'s wait and hand-off), `::shutdown` and the end of `::update 4`.
///
/// Each time a new character (an administrator under the development
/// configuration) moves with `::tele` and spawns coins with `::item`, then
/// the world is terminated. Afterwards:
/// - the wait answers `Terminated` (signal) or `SelfTerminated`;
/// - the connection ends without LOGOUT (86): the reactor's termination
///   comes before the players are cleared, as in the original;
///   `::update` delivers SystemUpdatePacket (85) with the countdown first;
/// - the termination found the players in the repository, and left none in
///   it or in the disconnection queue;
/// - once the saver thread has drained, every queued save was written and
///   the save file holds the new location and the coins.
///
/// With the signal, a second character attacks a man and logs out right
/// after the man's retaliation hits it (`combat-time` set: `allowRemoval`
/// false), so it is still in the disconnection queue
/// when the world terminates: the queue's forced clear saves it. With
/// `::shutdown`, a third character's save path is a directory, so its save
/// cannot be written: the summary reports the failed save (`run()` exits
/// with an error then). With `::update`, a character with a summoned
/// spirit wolf is online: the termination's save holds the familiar.
#[test]
fn live_world_termination_saves_every_player() {
    let Some((cache, data)) = inputs() else {
        eprintln!(
            "SKIPPED: the live world needs assets/cache and runs/startup-loaders-oracle/template (or RS09_CACHE / RS09_STARTUP_WORLD)"
        );
        return;
    };
    for (n, how) in [
        Termination::Signal,
        Termination::Shutdown,
        Termination::Update,
    ]
    .into_iter()
    .enumerate()
    {
        let saves =
            std::env::temp_dir().join(format!("rs09-live-termination-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&saves);
        let running = server::start(Options {
            data: data.clone(),
            cache: cache.clone(),
            saves: saves.clone(),
            verbose: std::env::var_os("RS09_LIVE_VERBOSE").is_some(),
            event_probe: Vec::new(),
            content_probe: None,
            quest_probe: false,
        })
        .expect("the live world boots");
        let limits = rs09_cache::Limits::default();
        let catalog = Arc::new(
            rs09_server::catalog::Catalog::new(
                rs09_cache::store::Store::open(
                    &cache,
                    rs09_cache::store::StorageMode::Resident,
                    limits,
                )
                .unwrap(),
                limits,
                1024,
                16 * 1024 * 1024,
            )
            .unwrap(),
        );
        let tokio = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(4)
            .enable_all()
            .build()
            .unwrap();
        let service = Service::new(
            catalog,
            Config {
                authenticator: Some(running.authenticator.clone()),
                world: Some(running.gate.clone()),
                ..Config::default()
            },
            530,
        )
        .unwrap();
        let name = format!("termination{n}");
        let queued = format!("termqueued{n}");
        let blocked = format!("termblock{n}");
        let familiar = format!("termfam{n}");
        let ended = running.ended();
        let terminate = running.terminate_flag();
        let players = saves.join("players");
        tokio.block_on(async {
            let server = service
                .start("127.0.0.1:0".parse().unwrap(), None)
                .await
                .unwrap();
            let mut one = enter(server.tcp, &name).await;
            one.send(command("tele 3221 3219 0")).await;
            one.until(Duration::from_secs(10), "::tele 3221 3219 0", |c| {
                c.position() == [3221, 3219, 0]
            })
            .await;
            one.send(command("item 995 7")).await;
            one.until(Duration::from_secs(5), "::item 995 7", |c| {
                c.containers
                    .get(&93)
                    .is_some_and(|c| c.values().any(|&(id, n)| id == 995 && n == 7))
            })
            .await;
            // A character kept online until the termination.
            let mut kept = None;
            match how {
                Termination::Signal => {
                    // A second character in combat with a man (7 hitpoints)
                    // leaves: allowRemoval keeps it in the queue.
                    let mut two = enter(server.tcp, &queued).await;
                    two.send(command("tele 3221 3219 0")).await;
                    two.until(Duration::from_secs(10), "the men nearby", |c| {
                        c.position() == [3221, 3219, 0]
                            && c.npcs.actors.values().any(|n| (1..=5).contains(&n.type_id))
                    })
                    .await;
                    attack_nearest(&mut two, &[1, 2, 3, 4, 5], "man").await;
                    // Only a victim's combat-time is set: wait for the man's
                    // retaliation (a hit mark on the character itself, a
                    // miss before the tutorial is complete), then leave
                    // within its ten seconds of combat.
                    let from = two.updates.len();
                    two.until_pinging(Duration::from_secs(90), "the man's hit", |c| {
                        c.updates[from..].iter().any(|(_, u)| {
                            u.extended.iter().any(|e| {
                                e.index == players::SELF
                                    && e.fields
                                        .iter()
                                        .any(|f| matches!(f, players::Field::Hit { .. }))
                            })
                        })
                    })
                    .await;
                    two.writer.close(1000, "logout").await.unwrap();
                    tokio::time::sleep(Duration::from_millis(1500)).await;
                }
                Termination::Shutdown => {
                    kept = Some(enter(server.tcp, &blocked).await);
                    // The save path becomes a directory: no save can land.
                    std::fs::create_dir_all(players.join(format!("{blocked}.json"))).unwrap();
                }
                Termination::Update => {
                    // A character with a summoned familiar (the live
                    // world's familiars): its first logout makes its save,
                    // which gets the spirit wolf pouch, Summoning 13 and
                    // Wolf Whistle; it logs in again and summons.
                    let first = enter(server.tcp, &familiar).await;
                    drop(first);
                    let save = players.join(format!("{familiar}.json"));
                    let end = Instant::now() + Duration::from_secs(20);
                    while !save.exists() {
                        assert!(Instant::now() < end, "{familiar}'s first save");
                        tokio::time::sleep(Duration::from_millis(200)).await;
                    }
                    tokio::time::sleep(Duration::from_secs(3)).await;
                    write_save_with(
                        &players,
                        &familiar,
                        &familiar,
                        [3222, 3222, 0],
                        &[(0, 12047, 1)],
                        |save| {
                            save["quests"]["questStages"]
                                .as_array_mut()
                                .expect("the save's quest stages")
                                .push(serde_json::json!({"questId": "146", "questStage": "100"}));
                            save["skills"][23]["static"] = Value::String("13".into());
                            save["skills"][23]["dynamic"] = Value::String("13".into());
                            save["skills"][23]["experience"] = Value::String("2107.0".into());
                        },
                    );
                    let mut fam = enter(server.tcp, &familiar).await;
                    fam.send(item_option4(12047, 0)).await;
                    fam.until_pinging(Duration::from_secs(15), "the spirit wolf summoned", |c| {
                        c.slot_of(93, 12047).is_none() && !nearest_npcs(c, &[6829]).is_empty()
                    })
                    .await;
                    kept = Some(fam);
                }
            }
            let from = one.frames.len();
            let outcome = match how {
                Termination::Signal => {
                    // The first signal fires at once, a second never does.
                    let fire = Arc::new(tokio::sync::Notify::new());
                    fire.notify_one();
                    let signal = || {
                        let fire = fire.clone();
                        async move { fire.notified().await }
                    };
                    server::await_termination(&terminate, &ended, signal, Duration::from_secs(60))
                        .await
                }
                Termination::Shutdown | Termination::Update => {
                    one.send(command(if how == Termination::Shutdown {
                        "shutdown"
                    } else {
                        "update 4"
                    }))
                    .await;
                    timeout(
                        Duration::from_secs(60),
                        server::await_termination(
                            &terminate,
                            &ended,
                            std::future::pending::<()>,
                            Duration::from_secs(60),
                        ),
                    )
                    .await
                    .unwrap_or_else(|_| panic!("{how:?}: the world did not end by itself"))
                }
            };
            assert_eq!(
                outcome,
                if how == Termination::Signal {
                    server::Ended::Terminated
                } else {
                    server::Ended::SelfTerminated
                },
                "{how:?}: how the wait ended"
            );
            one.until(Duration::from_secs(10), "the connection to end", |c| {
                c.closed
            })
            .await;
            let opcodes: Vec<u8> = one.frames[from..].iter().map(|f| f.opcode).collect();
            assert!(
                !opcodes.contains(&86),
                "{how:?}: no LOGOUT after the reactor's termination: {opcodes:?}"
            );
            if how == Termination::Update {
                let update = one.frames[from..]
                    .iter()
                    .find(|f| f.opcode == 85)
                    .unwrap_or_else(|| panic!("::update sends SystemUpdatePacket: {opcodes:?}"));
                assert_eq!(update.payload, [0, 4], "the countdown of ::update 4");
            }
            drop(kept);
            server.shutdown().await.unwrap();
        });
        // Waits for the saver thread to write everything queued.
        let summary = running.stop();
        eprintln!("{how:?}: {summary:?}");
        let t = summary.termination;
        assert_eq!(
            (t.players_left, t.queued_left),
            (0, 0),
            "{how:?}: nothing is left in the repository or the disconnection queue"
        );
        assert!(
            !summary.worker_panicked && t.failures == 0,
            "{how:?}: {summary:?}"
        );
        assert!(summary.saves_skipped.is_empty(), "{how:?}: {summary:?}");
        let online = 2;
        assert_eq!(
            t.players_at, online,
            "{how:?}: the players the termination found"
        );
        assert!(
            summary.saves_queued >= online as u64,
            "{how:?}: a save per player at least: {summary:?}"
        );
        if how == Termination::Shutdown {
            assert!(
                summary.saves_failed >= 1,
                "{how:?}: the blocked save fails: {summary:?}"
            );
            assert_eq!(
                summary.saves_written + summary.saves_failed,
                summary.saves_queued
            );
            assert!(
                summary
                    .problems()
                    .iter()
                    .any(|p| p.contains("could not be written")),
                "{how:?}: the failed save is a problem: {:?}",
                summary.problems()
            );
        } else {
            assert_eq!(summary.saves_failed, 0, "{how:?}: {summary:?}");
            assert_eq!(summary.saves_written, summary.saves_queued, "{how:?}");
            assert!(
                summary.problems().is_empty(),
                "{how:?}: {:?}",
                summary.problems()
            );
        }
        if how == Termination::Signal {
            assert!(
                t.queued_at >= 1,
                "{how:?}: the character in combat was still in the disconnection queue: {t:?}"
            );
            let text = std::fs::read_to_string(players.join(format!("{queued}.json")))
                .unwrap_or_else(|e| panic!("{queued}.json: {e}"));
            let saved: Value = serde_json::from_str(&text).unwrap();
            let location = saved["core_data"]["location"].as_str().unwrap().to_owned();
            let xyz: Vec<i32> = location.split(',').map(|v| v.parse().unwrap()).collect();
            assert!(
                (3210..3235).contains(&xyz[0]) && (3205..3235).contains(&xyz[1]),
                "{queued}'s saved location near the man: {location}"
            );
        }
        if how == Termination::Update {
            // The familiar summoned when the world terminated is in the
            // termination's save (PlayerSaver.saveFamiliarManager).
            let text = std::fs::read_to_string(players.join(format!("{familiar}.json")))
                .unwrap_or_else(|e| panic!("{familiar}.json: {e}"));
            let saved: Value = serde_json::from_str(&text).unwrap();
            assert_eq!(
                saved["familiarManager"]["familiar"]["originalId"], "6829",
                "the saved familiar: {}",
                saved["familiarManager"]
            );
        }
        let text = std::fs::read_to_string(players.join(format!("{name}.json")))
            .unwrap_or_else(|e| panic!("{how:?}: {name}.json: {e}"));
        let saved: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(
            saved["core_data"]["location"].as_str(),
            Some("3221,3219,0"),
            "{how:?}: the saved location"
        );
        let coins = saved["core_data"]["inventory"]
            .as_array()
            .unwrap()
            .iter()
            .any(|i| i["id"].as_str() == Some("995") && i["amount"].as_str() == Some("7"));
        assert!(
            coins,
            "{how:?}: the saved coins: {}",
            saved["core_data"]["inventory"]
        );
        assert!(
            std::fs::read_dir(&players).unwrap().all(|e| !e
                .unwrap()
                .file_name()
                .to_string_lossy()
                .ends_with(".tmp")),
            "{how:?}: no temporary save file is left"
        );
        let _ = std::fs::remove_dir_all(&saves);
    }
}

/// A panic inside the termination (`--features test-hooks` only:
/// `server::start_with_faults` injects it right before the second save the
/// termination hands to the saver). Two characters change something saved;
/// a signal terminates the world. The termination saves the first of them,
/// panics before the second, and does not reach its end, so the emergency
/// save saves the second, and only it. Both save files hold the changes,
/// each character is saved once after the worker stopped, and the summary
/// reports the problem (`run()` would exit with an error).
#[cfg(feature = "test-hooks")]
#[test]
fn live_world_termination_survives_a_panic_in_the_hook() {
    let Some((cache, data)) = inputs() else {
        eprintln!(
            "SKIPPED: the live world needs assets/cache and runs/startup-loaders-oracle/template (or RS09_CACHE / RS09_STARTUP_WORLD)"
        );
        return;
    };
    let saves = std::env::temp_dir().join(format!("rs09-live-panic-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&saves);
    let running = server::start_with_faults(
        Options {
            data,
            cache: cache.clone(),
            saves: saves.clone(),
            verbose: std::env::var_os("RS09_LIVE_VERBOSE").is_some(),
            event_probe: Vec::new(),
            content_probe: None,
            quest_probe: false,
        },
        rs09_server::world::live::test_hooks::Faults::panic_before_termination_save(1),
    )
    .expect("the live world boots");
    let limits = rs09_cache::Limits::default();
    let catalog = Arc::new(
        rs09_server::catalog::Catalog::new(
            rs09_cache::store::Store::open(
                &cache,
                rs09_cache::store::StorageMode::Resident,
                limits,
            )
            .unwrap(),
            limits,
            1024,
            16 * 1024 * 1024,
        )
        .unwrap(),
    );
    let tokio = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .enable_all()
        .build()
        .unwrap();
    let service = Service::new(
        catalog,
        Config {
            authenticator: Some(running.authenticator.clone()),
            world: Some(running.gate.clone()),
            ..Config::default()
        },
        530,
    )
    .unwrap();
    let names = ["panicone", "panictwo"];
    let ended = running.ended();
    let terminate = running.terminate_flag();
    tokio.block_on(async {
        let server = service
            .start("127.0.0.1:0".parse().unwrap(), None)
            .await
            .unwrap();
        let mut clients = Vec::new();
        for (n, name) in names.iter().enumerate() {
            let mut c = enter(server.tcp, name).await;
            let x = 3221 + n as i32;
            c.send(command(&format!("tele {x} 3219 0"))).await;
            c.until(Duration::from_secs(10), "::tele", |c| {
                c.position() == [x, 3219, 0]
            })
            .await;
            c.send(command("item 995 9")).await;
            c.until(Duration::from_secs(5), "::item 995 9", |c| {
                c.containers
                    .get(&93)
                    .is_some_and(|c| c.values().any(|&(id, n)| id == 995 && n == 9))
            })
            .await;
            clients.push(c);
        }
        let fire = Arc::new(tokio::sync::Notify::new());
        fire.notify_one();
        let signal = || {
            let fire = fire.clone();
            async move { fire.notified().await }
        };
        let outcome =
            server::await_termination(&terminate, &ended, signal, Duration::from_secs(60)).await;
        assert_eq!(
            outcome,
            server::Ended::Terminated,
            "the worker ends after the panic"
        );
        server.shutdown().await.unwrap();
        drop(clients);
    });
    let summary = running.stop();
    eprintln!("{summary:?}");
    assert!(
        !summary.worker_panicked,
        "the panic was in the hook, not a tick"
    );
    assert!(summary.termination.failures >= 1, "{summary:?}");
    assert!(!summary.problems().is_empty(), "run() fails: {summary:?}");
    let mut saved = summary.termination_saves.clone();
    saved.sort();
    assert_eq!(
        saved, names,
        "each character saved once after the worker stopped"
    );
    assert_eq!(summary.saves_failed, 0);
    assert_eq!(summary.saves_written, summary.saves_queued);
    for (n, name) in names.iter().enumerate() {
        let text = std::fs::read_to_string(saves.join(format!("players/{name}.json")))
            .unwrap_or_else(|e| panic!("{name}.json: {e}"));
        let saved: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(
            saved["core_data"]["location"].as_str().map(str::to_owned),
            Some(format!("{},3219,0", 3221 + n)),
            "{name}'s saved location"
        );
        assert!(
            saved["core_data"]["inventory"]
                .as_array()
                .unwrap()
                .iter()
                .any(|i| i["id"].as_str() == Some("995") && i["amount"].as_str() == Some("9")),
            "{name}'s saved coins"
        );
    }
    let _ = std::fs::remove_dir_all(&saves);
}

/// The scenario a headless client drives against a running live world at
/// `address` whose saves directory is `saves`: a new character, its login
/// tick against the world trace, a walk, a second character, both logouts,
/// the saves and a returning login.
async fn drive(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
    accounts: Option<&Arc<dyn rs09_server::auth::storage::AccountStorage>>,
    logged: Option<&std::sync::Mutex<Vec<String>>>,
) {
    // A new character.
    let (code, one) = Client::login(address, "traceone").await;
    assert_eq!(code, 2, "login reply");
    let mut one = one.unwrap();
    assert_eq!(one.index, 1, "first player's index");
    one.until(
        Duration::from_secs(10),
        "the rebuild and a player update",
        |c| c.base.is_some() && c.updates.len() >= 2,
    )
    .await;
    // A plain login logs no refusal and prints no stack trace (the world's
    // refusal and stack-trace lines, tapped per tick: server::Stats::logged).
    // LoginValidationPlugin's quest point cape check reaches ContentAPI
    // anyInEquipment, answered by the live ContentAPI binding.
    if let Some(logged) = logged {
        let lines = logged.lock().unwrap().clone();
        assert!(lines.is_empty(), "a plain login logged {lines:?}");
    }
    let rebuild = one.frames.iter().position(|f| f.opcode == 162).unwrap();
    let first_update = one.frames.iter().position(|f| f.opcode == 225).unwrap();
    eprintln!(
        "traceone: rebuild at frame {rebuild}, first player update at frame {first_update}, base {:?}",
        one.base
    );

    // The login tick against the world-trace's new-character login tick.
    // The login tick against the world-trace's new-character login tick.
    let original = original_login_tick("new-character", "traceone");
    let marker_of = |stack: &Option<Vec<String>>| {
        NOT_PORTED_SEGMENTS.iter().find(|(m, _)| {
            stack
                .as_ref()
                .is_some_and(|frames| frames.iter().any(|f| f.contains(m)))
        })
    };
    let wire = |f: &Frame| {
        let mut wire = vec![];
        f.write(Direction::ServerToClient, None, &mut wire).unwrap();
        hex(&wire)
    };
    let mine: Vec<String> = one.frames.iter().map(wire).collect();
    let mut removed: HashMap<&str, usize> = HashMap::new();
    let mut quest_tab = 0;
    // The ids (as written) of the varps the skipped quest tab entries set:
    // the content getConfig and updateVarps overrides the live world skips.
    let varp_id = |h: &str| match &h[..2] {
        "3c" => Some(h[2..6].to_owned()),
        "e2" => Some(h[10..14].to_owned()),
        _ => None,
    };
    let mut content_varps: Vec<String> = Vec::new();
    // The login reply is the transport's (checked above by code and index).
    let mut kept: Vec<(String, Option<Vec<String>>)> = Vec::new();
    for (entry, stack) in original.iter().skip(1) {
        match marker_of(stack) {
            Some((m, _)) if *m == "QuestRepository.syncronizeTab" => {
                // Native when it is the next native entry, byte for byte.
                if mine.get(kept.len()) == Some(entry) {
                    quest_tab += 1;
                    kept.push((entry.clone(), stack.clone()));
                } else {
                    *removed.entry(m).or_insert(0) += 1;
                    content_varps.extend(varp_id(entry));
                }
            }
            Some((m, _)) => *removed.entry(m).or_insert(0) += 1,
            None => kept.push((entry.clone(), stack.clone())),
        }
    }
    assert_eq!(quest_tab, QUEST_TAB_NATIVE, "native quest tab entries");
    for (marker, n) in NOT_PORTED_SEGMENTS {
        assert_eq!(removed.get(marker).copied().unwrap_or(0), *n, "{marker}");
    }
    // reinitVarps writes the player's varp map in HashMap order: the
    // varps the skipped calls set are missing from the native map, so
    // that segment is compared as a set (every native varp is one of the
    // original's, with its value); everything before it in order.
    let reinit = kept
        .iter()
        .position(|(_, s)| {
            s.as_ref()
                .is_some_and(|f| f.iter().any(|f| f.contains("reinitVarps")))
        })
        .expect("reinitVarps in the login tick");
    // Packets that carry InterfaceManager's packet counter: the skipped
    // calls' own counter-carrying packets advance the original's counter,
    // so these are compared by opcode and length, the rest byte for byte.
    let counted =
        |hex: &str| u8::from_str_radix(&hex[..2], 16).is_ok_and(|op| COUNTER_OPCODES.contains(&op));
    let mut exact = 0;
    let mut counter_only = 0;
    for (n, ((original, stack), native)) in kept[..reinit].iter().zip(&mine).enumerate() {
        if original == native {
            exact += 1;
            continue;
        }
        // LoginValidationPlugin is native: the new character's debug mode
        // (Player.toggleDebug) gives MusicPlayer.play's track name its " (id)"
        // as the original's has it, so no entry differs by text.
        assert!(
            counted(original) && original[..2] == native[..2] && original.len() == native.len(),
            "login tick entry {n}: native {native}, original {original} from {:?}",
            stack.as_ref().map(|s| s.iter().take(3).collect::<Vec<_>>())
        );
        counter_only += 1;
    }

    let original_varps: Vec<&String> = kept[reinit..]
        .iter()
        .take_while(|(h, _)| h.starts_with("3c") || h.starts_with("e2"))
        .map(|(h, _)| h)
        .collect();
    let native_varps: Vec<&String> = mine[reinit..]
        .iter()
        .take_while(|h| h.starts_with("3c") || h.starts_with("e2"))
        .collect();
    // A varp a skipped content override set in the original holds the
    // native base config's value instead: exactly The Golem's 437 (written
    // as p2add, 01 35), which TheGolemQuest's updateVarps changes.
    let mut differ = Vec::new();
    for varp in &native_varps {
        if original_varps.contains(varp) {
            continue;
        }
        assert!(
            varp_id(varp).is_some_and(|id| content_varps.contains(&id)),
            "reinitVarps: native {varp} is not the original's"
        );
        differ.push(varp_id(varp).unwrap());
    }
    assert_eq!(
        differ,
        ["0135"],
        "reinitVarps: the varps a skipped quest override changes (only The Golem's 437)"
    );
    // After reinitVarps the login tick has nothing the native world writes.
    assert_eq!(
        kept.len(),
        reinit + original_varps.len(),
        "entries after reinitVarps"
    );
    eprintln!(
        "login tick: {} original entries; {} answered as not ported; {reinit} before reinitVarps compared in order ({exact} byte for byte, {counter_only} counter-carrying by opcode and length); reinitVarps: {} native varps, all among the original's {}",
        original.len() - 1,
        removed.values().sum::<usize>(),
        native_varps.len(),
        original_varps.len()
    );

    // A walk: three tiles east.
    let start = one.position();
    let target = [start[0] + 3, start[1], start[2]];
    one.send(actions::worldspace_walk(target[0], target[1], false))
        .await;
    one.until(Duration::from_secs(10), "the walk to finish", |c| {
        c.position() == target
    })
    .await;
    let steps = one
        .updates
        .iter()
        .flat_map(|(_, u)| &u.movements)
        .filter(|m| matches!(m, players::Movement::Step { .. }))
        .count();
    assert!(steps >= 3, "walking steps in player updates: {steps}");
    eprintln!("traceone walked from {start:?} to {target:?} in {steps} steps");

    // NPCs: NPC updates (32) arrive and add NPCs near the player.
    one.until(
        Duration::from_secs(10),
        "an NPC added near the player",
        |c| {
            let base = c.base.unwrap();
            let here = c.position();
            c.npcs.actors.values().any(|n| {
                let [x, y] = [base[0] + n.tile[0], base[1] + n.tile[1]];
                (x - here[0]).abs() <= 15 && (y - here[1]).abs() <= 15
            })
        },
    )
    .await;
    let near: Vec<i32> = one.npcs.actors.values().map(|n| n.type_id).collect();
    eprintln!(
        "traceone: {} NPC updates, {} local NPCs (ids {:?})",
        one.npc_updates,
        one.npcs.local_ids.len(),
        &near[..near.len().min(8)]
    );
    // An NPC's first option (processNpcAction). "Talk-to" goes through the
    // native InteractionListeners (NPCTalkListener's catch-all): the
    // movement pulse to the NPC, the arrival, and
    // dialogueInterpreter.open(npc.id, npc), which finds no content dialogue
    // registered for the NPC (dialogue content is not ported) after stopping
    // it; the player ends beside the NPC. Any other first option is the
    // NPC's InteractPlugin with the legacy arrival: no content handler
    // answers, so "Nothing interesting happens.".
    let base = one.base.unwrap();
    let here = one.position();
    let (index, id) = one
        .npcs
        .actors
        .iter()
        .min_by_key(|(_, n)| {
            (base[0] + n.tile[0] - here[0]).abs() + (base[1] + n.tile[1] - here[1]).abs()
        })
        .map(|(i, n)| (*i, n.type_id))
        .unwrap();
    let from = one.messages.len();
    one.send(npc_option1(index as i32)).await;
    one.until(Duration::from_secs(20), "the NPC option's answer", |c| {
        let nothing = c.messages[from..]
            .iter()
            .any(|(_, m)| m.contains("Nothing interesting happens."));
        let talk = c.messages[from..]
            .iter()
            .any(|(_, m)| m.contains("Option: Talk-To"));
        let beside = c.npcs.actors.get(&index).is_some_and(|n| {
            let (base, here) = (c.base.unwrap(), c.position());
            (base[0] + n.tile[0] - here[0]).abs() <= 1 && (base[1] + n.tile[1] - here[1]).abs() <= 1
        });
        nothing || (talk && beside)
    })
    .await;
    let nothing = one.messages[from..]
        .iter()
        .any(|(_, m)| m.contains("Nothing interesting happens."));
    eprintln!(
        "traceone: NPC option 1 on NPC {index} ({id}): {}",
        if nothing {
            "Nothing interesting happens."
        } else {
            "Talk-to walked to it (no content dialogue registered)"
        }
    );

    // The tabs' buttons (IfAction, opcode 155: hash, slot).
    let button = |iface: i32, child: i32| {
        let mut payload = ((iface << 16) | child).to_be_bytes().to_vec();
        payload.extend((-1i16).to_be_bytes());
        Frame {
            opcode: 155,
            payload,
        }
    };
    let wire = |f: &Frame| {
        let mut wire = vec![];
        f.write(Direction::ServerToClient, None, &mut wire).unwrap();
        wire
    };
    // The weapon tab (CombatTabInterface, interface 92): button 3 selects
    // slot 1 through WeaponInterface.setAttackStyle; Settings sends varp 43.
    let style = wire(&updates::varp(43, 1));
    let from = one.frames.len();
    one.send(button(92, 3)).await;
    one.until(Duration::from_secs(10), "the attack style varp", |c| {
        c.frames[from..].iter().any(|f| wire(f) == style)
    })
    .await;
    // The music tab (MusicTabInterface, 187): button 11 toggles looping, varp 19.
    let looping = wire(&updates::varp(19, 1));
    let from = one.frames.len();
    one.send(button(187, 11)).await;
    one.until(Duration::from_secs(10), "the music looping varp", |c| {
        c.frames[from..].iter().any(|f| wire(f) == looping)
    })
    .await;
    // The emote tab (EmoteTabInterface, 464): button 2 is YES, animation 855.
    let from = one.updates.len();
    one.send(button(464, 2)).await;
    one.until(Duration::from_secs(10), "the YES emote's animation", |c| {
        c.updates[from..].iter().any(|(_, u)| {
            u.extended.iter().any(|e| {
                e.fields
                    .iter()
                    .any(|f| matches!(f, players::Field::Animation { id: 855, .. }))
            })
        })
    })
    .await;
    eprintln!("traceone: weapon tab style, music looping and the YES emote answered natively");

    // A second character sees the first, and the first sees it.
    let (code, two) = Client::login(address, "tracetwo").await;
    assert_eq!(code, 2);
    let mut two = two.unwrap();
    assert_eq!(two.index, 2);
    let (index_one, index_two) = (one.index as usize, two.index as usize);
    two.until(Duration::from_secs(10), "traceone added", |c| {
        c.updates.iter().any(|(_, u)| {
            u.movements
                .iter()
                .any(|m| matches!(m, players::Movement::Added { index, .. } if *index == index_one))
        })
    })
    .await;
    one.until(
        Duration::from_secs(10),
        "tracetwo added with its appearance",
        |c| {
            c.updates.iter().any(|(_, u)| {
                u.movements.iter().any(
                    |m| matches!(m, players::Movement::Added { index, .. } if *index == index_two),
                ) && u.extended.iter().any(|e| {
                    e.index == index_two
                        && e.fields
                            .iter()
                            .any(|f| matches!(f, players::Field::Appearance { .. }))
                })
            })
        },
    )
    .await;
    let appearance = two.updates.iter().flat_map(|(_, u)| &u.extended).any(|e| {
        e.index == index_one
            && e.fields
                .iter()
                .any(|f| matches!(f, players::Field::Appearance { .. }))
    });
    assert!(appearance, "tracetwo received traceone's appearance");
    eprintln!("traceone and tracetwo see each other");

    // tracetwo logs out (closes its connection); traceone sees it go.
    two.writer.close(1000, "logout").await.unwrap();
    one.until(Duration::from_secs(15), "tracetwo removed", |c| {
        c.updates
            .iter()
            .any(|(_, u)| u.removed.contains(&index_two))
            || c.players.players[index_two].is_none()
    })
    .await;
    // Where traceone is when it leaves (it walked, then walked to the NPC).
    let target = one.position();
    let players = saves.join("players");
    let before = save_stamp(&players, "traceone");
    one.writer.close(1000, "logout").await.unwrap();

    // Both saves are written by the saver thread.
    let end = Instant::now() + Duration::from_secs(15);
    while !(players.join("traceone.json").exists() && players.join("tracetwo.json").exists()) {
        assert!(Instant::now() < end, "saves were not written");
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    // Give the queue the ticks it needs to remove both characters.
    tokio::time::sleep(Duration::from_secs(3)).await;
    for name in ["traceone", "tracetwo"] {
        let text = std::fs::read_to_string(players.join(format!("{name}.json"))).unwrap();
        let json = rs09_server::player::save::parser::parse_text(&text)
            .unwrap_or_else(|e| panic!("{name}.json: {e:?}"));
        assert!(json.get("core_data").is_some(), "{name}.json has core_data");
    }
    // An autosave can hold traceone before its walk to the NPC.
    let location = format!("{},{},{}", target[0], target[1], target[2]);
    logout_save(
        &players,
        "traceone",
        before,
        &format!("the location {location}"),
        None,
        |s| s["core_data"]["location"] == location.as_str(),
    )
    .await;

    // RS09_LIVE_SCENARIOS=a,b runs only the named scenarios after the first
    // character's save (a shortcut while working on one of them).
    if let Some(list) = std::env::var_os("RS09_LIVE_SCENARIOS") {
        for name in list.to_string_lossy().split(',') {
            match name.trim() {
                "items" => items_scenario(address, saves).await,
                "wilderness" => wilderness_scenario(address, saves).await,
                "scenery" => scenery_scenario(address, saves).await,
                "interfaces" => interfaces_scenario(address, saves).await,
                "interfacescombat" => interfaces_combat_scenario(address, saves).await,
                "climb" => climb_scenario(address, saves).await,
                "doors" => {
                    let restore = tokio::spawn(door_restore_scenario(address, saves.to_path_buf()));
                    door_scenario(address, saves).await;
                    restore.await.expect("the door restoration scenario");
                }
                "combat" => combat_scenario(address, saves).await,
                "runecrafting" => runecrafting_scenario(address, saves, accounts).await,
                "abyss" => abyss_scenario(address, saves).await,
                "werewolf" => werewolf_scenario(address, saves).await,
                "swamptoad" => swamp_toad_scenario(address, saves).await,
                "slayerhelm" => slayer_helm_scenario(address, saves).await,
                "tanning" => tanning_scenario(address, saves).await,
                "yakarmour" => yak_armour_scenario(address, saves).await,
                "craftingguild" => crafting_guild_scenario(address, saves).await,
                "house" => house_scenario(address, saves).await,
                "aggression" => aggression_scenario(address, saves).await,
                "block" => block_scenario(address, saves).await,
                "goblins" => goblins_scenario(address, saves).await,
                "sametile" => same_tile_scenario(address, saves).await,
                "moving" => moving_target_scenario(address, saves).await,
                "mutual" => mutual_chase_scenario(address, saves).await,
                "death" => death_scenario(address, saves).await,
                "grave" => grave_scenario(address, saves, accounts).await,
                "subclass" => subclass_scenario(address, saves).await,
                "dragon" => dragon_scenario(address, saves).await,
                "ranged" => ranged_scenario(address, saves).await,
                "special" => special_scenario(address, saves).await,
                "bank" => bank_scenario(address, saves).await,
                "booth" => booth_scenario(address, saves).await,
                "chest" => chest_scenario(address, saves).await,
                "depositbox" => deposit_box_scenario(address, saves).await,
                "lumbydeposit" => lumbridge_deposit_box_scenario(address, saves).await,
                "bankrefusals" => bank_refusals_scenario(address, saves).await,
                "shop" => shop_scenario(address, saves).await,
                "trade" => trade_scenario(address, saves).await,
                "follow" => follow_scenario(address, saves).await,
                "eat" => eat_scenario(address, saves).await,
                "run" => run_toggle_scenario(address, saves).await,
                "usewith" => use_with_scenario(address, saves).await,
                "cookrecipes" => cook_recipes_scenario(address, saves).await,
                "nomilk" => milk_without_bucket_scenario(address, saves).await,
                "gather" => gather_scenario(address, saves).await,
                "digsite" => digsite_scenario(address, saves).await,
                "agilitymore" => agility_more_parts(address, &saves.join("players")).await,
                "zonedoor" => zone_door_part(address, &saves.join("players")).await,
                "zonenpc" => zone_npc_part(address, &saves.join("players")).await,
                "magic" => magic_scenario(address, saves).await,
                "teleport" => teleport_scenario(address, saves).await,
                "modernteleports" => modern_teleports_scenario(address, saves).await,
                "alchemy" => alchemy_scenario(address, saves).await,
                "superheat" => superheat_scenario(address, saves).await,
                "bonesto" => bones_to_scenario(address, saves).await,
                "enchant" => enchant_scenario(address, saves).await,
                "bolts" => bolts_scenario(address, saves).await,
                "charge" => charge_scenario(address, saves).await,
                "telegrab" => telegrab_scenario(address, saves).await,
                "bountylocate" => bounty_locate_scenario(address, saves).await,
                "chargeorb" => charge_orb_scenario(address, saves).await,
                "effects" => effects_scenario(address, saves).await,
                "appearance" => appearance_scenario(address, saves).await,
                "reconnect" => reconnect_scenario(address, saves).await,
                "familiar" => familiar_scenario(address, saves).await,
                "familiarcombat" => familiar_combat_scenario(address, saves).await,
                "familiarskill" => familiar_skill_scenario(address, saves).await,
                "familiarclasses" => familiar_classes_scenario(address, saves).await,
                "familiarboosts" => familiar_boosts_scenario(address, saves).await,
                "familiarsupport" => familiar_support_scenario(address, saves).await,
                "familiarvoid" => familiar_void_scenario(address, saves).await,
                "familiardrops" => familiar_drops_scenario(address, saves).await,
                "incubator" => incubator_scenario(address, saves).await,
                "summoning" => summoning_scenario(address, saves, logged).await,
                "commands" => commands_scenario(address, saves, accounts).await,
                "prayerhook" => prayer_hook_scenario(address, saves.to_path_buf()).await,
                "events" => events_scenario(address, saves).await,
                "multiway" => multiway_scenario(address, saves).await,
                "donie" => donie_scenario(address, saves).await,
                "skilltutors" => skill_tutors_scenario(address, saves).await,
                "woodsman" => woodsman_scenario(address, saves).await,
                "lumbridgeguide" => lumbridge_guide_scenario(address, saves, accounts).await,
                "harlan" => harlan_scenario(address, saves).await,
                "nemarti" => nemarti_scenario(address, saves).await,
                "mikasi" => mikasi_scenario(address, saves).await,
                "everyday" => everyday_scenario(address, saves).await,
                "farming" => farming_scenario(address, saves).await,
                "patchzone" => patch_zone_scenario(address, saves).await,
                "hunter" => hunter_scenario(address, saves).await,
                "slayer" => slayer_scenario(address, saves).await,
                "slayercombat" => slayer_combat_scenario(address, saves).await,
                "quests" => quests_scenario(address, saves).await,
                other if dialogue_scenario_path(other).is_file() => {
                    dialogue_scenario(address, saves, other).await
                }
                other if listener_scenario_path(other).is_file() => {
                    listener_scenario(address, saves, other).await
                }
                other if quest_scenario_path(other).is_file() => {
                    quest_scenario(address, saves, other).await
                }
                other => panic!("RS09_LIVE_SCENARIOS: no scenario {other}"),
            }
        }
        return;
    }
    if std::env::var_os("RS09_LIVE_COMBAT_ONLY").is_some() {
        combat_scenario(address, saves).await;
        aggression_scenario(address, saves).await;
        block_scenario(address, saves).await;
        same_tile_scenario(address, saves).await;
        moving_target_scenario(address, saves).await;
        mutual_chase_scenario(address, saves).await;
        death_scenario(address, saves).await;
        grave_scenario(address, saves, accounts).await;
        subclass_scenario(address, saves).await;
        dragon_scenario(address, saves).await;
        ranged_scenario(address, saves).await;
        magic_scenario(address, saves).await;
        special_scenario(address, saves).await;
        return;
    }
    // traceone returns: the native parser loads the save at login.
    let (code, again) = Client::login(address, "traceone").await;
    assert_eq!(code, 2, "returning login");
    let mut again = again.unwrap();
    again
        .until(Duration::from_secs(10), "the returning rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    assert_eq!(again.position(), target, "returning character's location");
    again.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // Hitpoints restoration (SkillRestore, installed by addAutoTimers) runs
    // beside the other scenarios: it needs about a hundred ticks.
    let healer = tokio::spawn(heal_scenario(address, saves.to_path_buf()));
    // Entity event dispatch reaching an engine hook: about a minute too.
    let hook = tokio::spawn(prayer_hook_scenario(address, saves.to_path_buf()));
    // A door's 500-tick restoration, also beside the other scenarios.
    let restorer = tokio::spawn(door_restore_scenario(address, saves.to_path_buf()));
    items_scenario(address, saves).await;
    wilderness_scenario(address, saves).await;
    scenery_scenario(address, saves).await;
    door_scenario(address, saves).await;
    interfaces_scenario(address, saves).await;
    interfaces_combat_scenario(address, saves).await;
    climb_scenario(address, saves).await;
    combat_scenario(address, saves).await;
    aggression_scenario(address, saves).await;
    block_scenario(address, saves).await;
    same_tile_scenario(address, saves).await;
    moving_target_scenario(address, saves).await;
    mutual_chase_scenario(address, saves).await;
    death_scenario(address, saves).await;
    grave_scenario(address, saves, accounts).await;
    subclass_scenario(address, saves).await;
    dragon_scenario(address, saves).await;
    ranged_scenario(address, saves).await;
    special_scenario(address, saves).await;
    bank_scenario(address, saves).await;
    booth_scenario(address, saves).await;
    chest_scenario(address, saves).await;
    deposit_box_scenario(address, saves).await;
    lumbridge_deposit_box_scenario(address, saves).await;
    bank_refusals_scenario(address, saves).await;
    shop_scenario(address, saves).await;
    trade_scenario(address, saves).await;
    follow_scenario(address, saves).await;
    eat_scenario(address, saves).await;
    run_toggle_scenario(address, saves).await;
    use_with_scenario(address, saves).await;
    cook_recipes_scenario(address, saves).await;
    gather_scenario(address, saves).await;
    digsite_scenario(address, saves).await;
    magic_scenario(address, saves).await;
    teleport_scenario(address, saves).await;
    modern_teleports_scenario(address, saves).await;
    alchemy_scenario(address, saves).await;
    superheat_scenario(address, saves).await;
    bones_to_scenario(address, saves).await;
    enchant_scenario(address, saves).await;
    bolts_scenario(address, saves).await;
    charge_scenario(address, saves).await;
    telegrab_scenario(address, saves).await;
    bounty_locate_scenario(address, saves).await;
    charge_orb_scenario(address, saves).await;
    effects_scenario(address, saves).await;
    appearance_scenario(address, saves).await;
    reconnect_scenario(address, saves).await;
    familiar_scenario(address, saves).await;
    familiar_combat_scenario(address, saves).await;
    familiar_skill_scenario(address, saves).await;
    familiar_classes_scenario(address, saves).await;
    familiar_boosts_scenario(address, saves).await;
    familiar_support_scenario(address, saves).await;
    familiar_void_scenario(address, saves).await;
    familiar_drops_scenario(address, saves).await;
    incubator_scenario(address, saves).await;
    summoning_scenario(address, saves, logged).await;
    commands_scenario(address, saves, accounts).await;
    events_scenario(address, saves).await;
    multiway_scenario(address, saves).await;
    donie_scenario(address, saves).await;
    skill_tutors_scenario(address, saves).await;
    woodsman_scenario(address, saves).await;
    lumbridge_guide_scenario(address, saves, accounts).await;
    harlan_scenario(address, saves).await;
    nemarti_scenario(address, saves).await;
    mikasi_scenario(address, saves).await;
    everyday_scenario(address, saves).await;
    farming_scenario(address, saves).await;
    patch_zone_scenario(address, saves).await;
    hunter_scenario(address, saves).await;
    slayer_scenario(address, saves).await;
    slayer_combat_scenario(address, saves).await;
    for name in dialogue_scenarios() {
        dialogue_scenario(address, saves, &name).await;
    }
    quests_scenario(address, saves).await;
    runecrafting_scenario(address, saves, accounts).await;
    abyss_scenario(address, saves).await;
    werewolf_scenario(address, saves).await;
    swamp_toad_scenario(address, saves).await;
    slayer_helm_scenario(address, saves).await;
    tanning_scenario(address, saves).await;
    yak_armour_scenario(address, saves).await;
    crafting_guild_scenario(address, saves).await;
    house_scenario(address, saves).await;
    for name in quest_scenarios() {
        quest_scenario(address, saves, &name).await;
    }
    for name in listener_scenarios() {
        listener_scenario(address, saves, &name).await;
    }
    healer.await.expect("the heal scenario");
    hook.await.expect("the prayer hook scenario");
    restorer.await.expect("the door restoration scenario");
}

/// A player's death: a saved character with one hitpoint, the tutorial
/// complete (so `handleImpact` keeps the damage) and `allow_admin_aggression`,
/// next to the Lumbridge swamp's giant rats. A rat's hit leaves it without
/// lifepoints: `Entity.startDeath`, the death task (`DeathTask`, a strong
/// pulse), `Player.commenceDeath`, then `Player.finalizeDeath`
/// (`world/player_death`): "Oh dear, you are dead!", the skills restored,
/// the death screen (153) opened and the respawn location. The test
/// accounts are administrators: nothing is lost (no grave, no drop).
async fn death_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let at = [3196, 3206, 0];
    write_save_with(
        &players,
        "traceone",
        "deathone",
        at,
        &[(0, 1205, 1)],
        |save| {
            save["skills"][3]["lifepoints"] = Value::String("1".into());
            let list = save
                .as_object_mut()
                .unwrap()
                .entry("attributes")
                .or_insert_with(|| Value::Array(vec![]));
            for key in ["allow_admin_aggression", "tutorial:complete"] {
                list.as_array_mut()
                    .unwrap()
                    .push(serde_json::json!({"key": key, "type": "bool", "value": true}));
            }
        },
    );
    let (code, one) = Client::login(address, "deathone").await;
    assert_eq!(code, 2, "deathone's login");
    let mut one = one.unwrap();
    let started = Instant::now();
    // tutorial:complete: LoginConfiguration.sendLobbyScreen (the welcome
    // screen 378 with LastLoginInfo); its play button (140) runs
    // configureGameWorld a tick later.
    one.until(Duration::from_secs(10), "deathone's lobby", |c| {
        c.base.is_some() && c.frames.iter().any(|f| f.opcode == 164)
    })
    .await;
    // The visual client sends Close (184) before the button:
    // LoginInterface's onClose(378) refuses it while "login" is unlocked,
    // so the screen stays open for the button.
    one.send(frame(184, &[])).await;
    one.send(button(378, 140)).await;
    one.until(Duration::from_secs(10), "deathone in the game world", |c| {
        !c.updates.is_empty()
    })
    .await;
    eprintln!(
        "deathone logged in at {:?}: hitpoints {:?}",
        one.position(),
        one.skills.get(&3)
    );
    one.until_pinging(Duration::from_secs(120), "Oh dear, you are dead!", |c| {
        c.messages
            .iter()
            .any(|(_, m)| m == "Oh dear, you are dead!")
    })
    .await;
    let died = started.elapsed();
    one.until(
        Duration::from_secs(10),
        "the death screen and the restored hitpoints",
        |c| c.opened.iter().any(|(_, id)| *id == 153) && c.skills.get(&3).map(|s| s.0) == Some(10),
    )
    .await;
    let position = one.position();
    eprintln!(
        "deathone: killed by a giant rat after {:.1} s; death screen 153 opened, hitpoints {:?}, respawned at {position:?}; inventory {:?}",
        died.as_secs_f64(),
        one.skills.get(&3),
        one.containers.get(&93)
    );
    assert_ne!(position, at, "deathone respawned away from the rats");
    assert_eq!(
        one.messages
            .iter()
            .filter(|(_, m)| m == "Oh dear, you are dead!")
            .count(),
        1,
        "finalizeDeath ran once (the death task did not fail and stop again)"
    );
    assert_eq!(
        one.containers.get(&93).and_then(|c| c.get(&0)).map(|i| i.0),
        Some(1205),
        "an administrator keeps its items"
    );
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// A regular player's death leaves a grave: `graveone` (an account
/// registered as a regular player before its first login, one hitpoint,
/// `tutorial:complete`, six items) is killed by a giant rat. The three most
/// valuable items are kept; the other three go into a grave
/// (`GraveController.allowGenerate`, `produceGrave`, `Grave.initialize`):
/// a grave NPC made at runtime (`new Grave()`, `transform`, `init`) stands
/// where it died, the lost items lie there as ground items private to it
/// (with the bones), it is told how long the grave lasts and gets the hint
/// icon from `Grave.tick`; `gravewatch`, standing nearby, sees the grave NPC
/// (id 6565, MEM_PLAQUE) added and none of the private items. Needs the
/// in-process world's account storage (`None` against a running server).
async fn grave_scenario(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
    accounts: Option<&Arc<dyn rs09_server::auth::storage::AccountStorage>>,
) {
    let Some(accounts) = accounts else {
        eprintln!("SKIPPED: the grave scenario registers a regular player's account in-process");
        return;
    };
    let players = saves.join("players");
    let at = [3196, 3206, 0];
    // Bronze dagger, sword, axe, pickaxe, wooden shield, bowl.
    let items = [1205, 1277, 1351, 1265, 1171, 1923];
    let inventory: Vec<(i32, i32, i32)> = items
        .iter()
        .enumerate()
        .map(|(slot, id)| (slot as i32, *id, 1))
        .collect();
    write_save_with(&players, "traceone", "graveone", at, &inventory, |save| {
        save["skills"][3]["lifepoints"] = Value::String("1".into());
        let list = save
            .as_object_mut()
            .unwrap()
            .entry("attributes")
            .or_insert_with(|| Value::Array(vec![]));
        list.as_array_mut()
            .unwrap()
            .push(serde_json::json!({"key": "tutorial:complete", "type": "bool", "value": true}));
    });
    write_save(&players, "traceone", "gravewatch", [3199, 3209, 0], &[]);
    {
        let mut account = rs09_server::auth::account::UserAccountInfo::create_default(0);
        account.username = "graveone".into();
        account.rights = 0;
        accounts
            .store(account.shared())
            .expect("graveone's account");
    }
    let (code, watch) = Client::login(address, "gravewatch").await;
    assert_eq!(code, 2, "gravewatch's login");
    let mut watch = watch.unwrap();
    watch
        .until(Duration::from_secs(10), "gravewatch in the world", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    let (code, one) = Client::login(address, "graveone").await;
    assert_eq!(code, 2, "graveone's login");
    let mut one = one.unwrap();
    one.until(Duration::from_secs(10), "graveone's lobby", |c| {
        c.base.is_some() && c.frames.iter().any(|f| f.opcode == 164)
    })
    .await;
    one.send(button(378, 140)).await;
    one.until(Duration::from_secs(10), "graveone in the game world", |c| {
        !c.updates.is_empty()
    })
    .await;
    let started = Instant::now();
    let mut ping = Instant::now();
    let mut died_at = one.position();
    while !one
        .messages
        .iter()
        .any(|(_, m)| m == "Oh dear, you are dead!")
    {
        assert!(
            started.elapsed() < Duration::from_secs(120),
            "graveone was not killed"
        );
        died_at = one.position();
        if ping.elapsed() > Duration::from_secs(5) {
            one.send(frame(93, &[])).await;
            watch.send(frame(93, &[])).await;
            ping = Instant::now();
        }
        one.pump(Duration::from_millis(100)).await;
        watch.pump(Duration::from_millis(100)).await;
    }
    let notice = "<col=ff0000>Because of your current gravestone, you have 2 minutes to get your items back.</col> ";
    one.until(Duration::from_secs(10), "the grave's notice", |c| {
        c.messages.iter().any(|(_, m)| m == notice)
    })
    .await;
    // The kept items are the three most valuable; the other three and the
    // bones lie on the grave's tile, private to graveone.
    one.until(Duration::from_secs(10), "the grave's items", |c| {
        let ground = c.ground_ids(died_at);
        ground.contains(&526) && ground.len() >= 4
    })
    .await;
    let kept: Vec<i32> = one
        .containers
        .get(&93)
        .map(|c| c.values().map(|(id, _)| *id).collect())
        .unwrap_or_default();
    let ground = one.ground_ids(died_at);
    assert_eq!(kept.len(), 3, "three items kept: {kept:?}");
    for id in items {
        assert!(
            kept.contains(&id) || ground.contains(&id),
            "item {id} is neither kept nor in the grave (kept {kept:?}, ground {ground:?})"
        );
    }
    // Grave.tick: the owner's hint icon on the grave NPC (HintIcon 217,
    // slot 0, an NPC target).
    one.until(Duration::from_secs(10), "the grave's hint icon", |c| {
        c.frames
            .iter()
            .any(|f| f.opcode == 217 && f.payload.first() == Some(&1))
    })
    .await;
    // gravewatch sees the grave NPC (MEM_PLAQUE, 6565) and not the items.
    watch
        .until(Duration::from_secs(10), "the grave NPC", |c| {
            c.npcs.actors.values().any(|n| n.type_id == 6565)
        })
        .await;
    assert!(
        watch
            .ground_ids(died_at)
            .iter()
            .all(|id| !items.contains(id)),
        "gravewatch sees graveone's private grave items"
    );
    eprintln!(
        "graveone died at {died_at:?} after {:.1} s: kept {kept:?}, grave items {ground:?}, the grave NPC 6565 seen by gravewatch",
        started.elapsed().as_secs_f64()
    );
    // A runtime NPC's option (GraveController's "read", a walking listener
    // whose arrival asks ZoneMonitor.interact): the grave's text (266).
    let grave = watch
        .npcs
        .actors
        .iter()
        .find(|(_, n)| n.type_id == 6565)
        .map(|(i, _)| *i as i32)
        .unwrap();
    let opened = watch.opened.len();
    watch.send(npc_option1(grave)).await;
    watch
        .until_pinging(Duration::from_secs(15), "the grave's text", |c| {
            c.opened[opened..].iter().any(|(_, id)| *id == 266)
        })
        .await;
    eprintln!("gravewatch read graveone's grave (a runtime NPC's listener option)");
    one.writer.close(1000, "logout").await.unwrap();
    watch.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The varps (opcode 60/226 through `updates::ServerUpdate`) a client saw,
/// in order: (frame number, id, value).
fn varps(c: &Client) -> Vec<(usize, i32, i32)> {
    c.frames
        .iter()
        .enumerate()
        .filter_map(|(n, f)| match updates::ServerUpdate::decode(f) {
            Ok(Some(updates::ServerUpdate::Varp { id, value })) => Some((n, id, value)),
            _ => None,
        })
        .collect()
}

/// A weapon special attack: a saved character in the Lumbridge chicken pen
/// wielding a dragon dagger (1215) turns the special bar on (the combat
/// tab's special bar button: CombatTabInterface's pulse, `toggleSpecialBar`,
/// varp 301 = 1), then attacks a chicken: `Player.getSwingHandler` finds
/// the registered Puncture handler (`CombatSwingHandler.register` at boot),
/// its swing drains 25 energy (varp 300 from 1000 to 750) and turns the bar
/// off, and the hits land.
async fn special_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let at = [3232, 3294, 0];
    write_save_with(&players, "traceone", "specone", at, &[], |save| {
        save["core_data"]["equipment"] =
            serde_json::json!([{"slot": "3", "id": "1215", "amount": "1", "charge": "1000"}]);
        for skill in [0, 2] {
            save["skills"][skill]["static"] = Value::String("60".into());
            save["skills"][skill]["dynamic"] = Value::String("60".into());
            save["skills"][skill]["experience"] = Value::String("273742.0".into());
        }
    });
    let (code, one) = Client::login(address, "specone").await;
    assert_eq!(code, 2, "specone's login");
    let mut one = one.unwrap();
    one.until(Duration::from_secs(10), "specone's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty() && !c.npcs.actors.is_empty()
    })
    .await;
    let tab = one
        .opened
        .iter()
        .rev()
        .map(|(_, id)| *id)
        .find(|id| (75..=93).contains(id))
        .expect("the weapon tab's interface");
    let from = one.frames.len();
    one.send(button(tab, 10)).await;
    one.until(
        Duration::from_secs(10),
        "the special bar on (varp 301 = 1)",
        |c| {
            varps(c)
                .iter()
                .any(|(n, id, v)| *n >= from && *id == 301 && *v == 1)
        },
    )
    .await;
    eprintln!("specone: the special bar of weapon tab {tab} is on");
    let base = one.base.unwrap();
    let here = one.position();
    let mut chickens: Vec<(usize, [i32; 3])> = one
        .npcs
        .actors
        .iter()
        .filter(|(_, n)| n.type_id == 41 || n.type_id == 1017)
        .map(|(i, n)| (*i, [base[0] + n.tile[0], base[1] + n.tile[1], base[2]]))
        .collect();
    chickens.sort_by_key(|(_, t)| (t[0] - here[0]).abs() + (t[1] - here[1]).abs());
    let from = one.frames.len();
    let mut drained = false;
    for (index, tile) in chickens.into_iter().take(4) {
        eprintln!("specone at {here:?} attacks chicken {index} at {tile:?}");
        one.send(frame(3, &[&la16(index as i32)])).await;
        let end = Instant::now() + Duration::from_secs(20);
        let mut ping = Instant::now();
        while Instant::now() < end
            && !varps(&one)
                .iter()
                .any(|(n, id, v)| *n >= from && *id == 300 && *v == 750)
        {
            one.pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
        }
        if varps(&one)
            .iter()
            .any(|(n, id, v)| *n >= from && *id == 300 && *v == 750)
        {
            drained = true;
            break;
        }
        one.send(frame(93, &[])).await;
    }
    assert!(
        drained,
        "Puncture drained 25 special energy (varp 300 = 750)"
    );
    let bar_off = varps(&one)
        .iter()
        .any(|(n, id, v)| *n >= from && *id == 301 && *v == 0);
    eprintln!(
        "specone: Puncture swung: special energy 750/1000, bar turned off: {bar_off}; varps {:?}",
        varps(&one)
            .iter()
            .filter(|(n, id, _)| *n >= from && (*id == 300 || *id == 301))
            .collect::<Vec<_>>()
    );
    assert!(bar_off, "drainSpecial turned the bar off (varp 301 = 0)");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// A ranged attack: a saved character in the Lumbridge chicken pen with a
/// shortbow (841) worn and bronze arrows (882) in the ammunition slot uses
/// Attack on a chicken: the range swing handler, the arrow's projectile
/// (`Projectile.send`: zone update 16 in the chunk update), `useAmmo`
/// (`equipment.replace`: one arrow fewer) and a hit mark on the chicken.
async fn ranged_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let at = [3232, 3294, 0];
    write_save_with(&players, "traceone", "rangeone", at, &[], |save| {
        save["core_data"]["equipment"] = serde_json::json!([
            {"slot": "3", "id": "841", "amount": "1", "charge": "1000"},
            {"slot": "13", "id": "882", "amount": "100", "charge": "1000"}
        ]);
        save["skills"][4]["static"] = Value::String("40".into());
        save["skills"][4]["dynamic"] = Value::String("40".into());
        save["skills"][4]["experience"] = Value::String("37224.0".into());
    });
    let (code, one) = Client::login(address, "rangeone").await;
    assert_eq!(code, 2, "rangeone's login");
    let mut one = one.unwrap();
    one.until(Duration::from_secs(10), "rangeone's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty() && !c.npcs.actors.is_empty()
    })
    .await;
    let base = one.base.unwrap();
    let here = one.position();
    let mut chickens: Vec<(usize, [i32; 3])> = one
        .npcs
        .actors
        .iter()
        .filter(|(_, n)| n.type_id == 41 || n.type_id == 1017)
        .map(|(i, n)| (*i, [base[0] + n.tile[0], base[1] + n.tile[1], base[2]]))
        .collect();
    chickens.sort_by_key(|(_, t)| (t[0] - here[0]).abs() + (t[1] - here[1]).abs());
    let started = Instant::now();
    let hits_from = one.npc_hits.len();
    let shots_from = one.projectiles.len();
    let mut chosen = None;
    for (index, tile) in chickens.into_iter().take(4) {
        eprintln!("rangeone at {here:?} shoots at chicken {index} at {tile:?}");
        one.send(frame(3, &[&la16(index as i32)])).await;
        let end = Instant::now() + Duration::from_secs(20);
        let mut ping = Instant::now();
        while Instant::now() < end
            && !one.npc_hits[hits_from..]
                .iter()
                .any(|(i, _, _)| *i == index)
        {
            one.pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
        }
        if one.npc_hits[hits_from..]
            .iter()
            .any(|(i, _, _)| *i == index)
        {
            chosen = Some(index);
            break;
        }
        one.send(frame(93, &[])).await;
    }
    let index = chosen.expect("a ranged hit mark on a chicken");
    let shots: Vec<_> = one.projectiles[shots_from..]
        .iter()
        .map(|(_, p)| (p.spot, p.target, p.start_height, p.end_height))
        .collect();
    let arrows = one
        .containers
        .get(&94)
        .and_then(|c| c.get(&13))
        .map(|i| i.1);
    eprintln!(
        "rangeone: hit mark on chicken {index} after {:.1} s; projectiles {shots:?}; arrows left {arrows:?}",
        started.elapsed().as_secs_f64()
    );
    assert!(
        one.projectiles[shots_from..]
            .iter()
            .any(|(_, p)| p.target == index as i32 + 1),
        "an arrow's projectile toward the chicken"
    );
    assert!(
        arrows.is_some_and(|a| a < 100),
        "useAmmo took arrows from the quiver"
    );
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// A combat spell on an NPC: a saved character in the Lumbridge chicken pen
/// with magic 40 and air and mind runes casts Wind Strike (standard book
/// 192, button 1) on the nearest chicken with the spell-on-NPC packet (239):
/// processComponentUseWith, MagicSpell.castSpell, CombatSpell.cast (the
/// spell set on the properties, the combat pulse started), the magic swing
/// handler (meetsRequirements removes one air and one mind rune), the
/// spell's projectile (91) toward the chicken, its hit mark and the magic
/// experience.
async fn magic_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let at = [3232, 3294, 0];
    write_save_with(
        &players,
        "traceone",
        "mageone",
        at,
        &[(0, 556, 100), (1, 558, 100)],
        |save| {
            save["skills"][6]["static"] = Value::String("40".into());
            save["skills"][6]["dynamic"] = Value::String("40".into());
            save["skills"][6]["experience"] = Value::String("37224.0".into());
            // Before the tutorial is complete addExperience caps a skill
            // at 175 experience.
            save.as_object_mut()
                .unwrap()
                .entry("attributes")
                .or_insert_with(|| Value::Array(vec![]))
                .as_array_mut()
                .unwrap()
                .push(
                    serde_json::json!({"key": "tutorial:complete", "type": "bool", "value": true}),
                );
        },
    );
    let (code, one) = Client::login(address, "mageone").await;
    assert_eq!(code, 2, "mageone's login");
    let mut one = one.unwrap();
    // tutorial:complete: the welcome screen (378) first; its play button.
    one.until(Duration::from_secs(10), "mageone's lobby", |c| {
        c.base.is_some() && c.frames.iter().any(|f| f.opcode == 164)
    })
    .await;
    one.send(button(378, 140)).await;
    one.until(Duration::from_secs(10), "mageone's rebuild", |c| {
        c.base.is_some()
            && !c.updates.is_empty()
            && !c.npcs.actors.is_empty()
            && c.containers.get(&93).is_some_and(|c| c.len() == 2)
    })
    .await;
    let base = one.base.unwrap();
    let here = one.position();
    let mut chickens: Vec<(usize, [i32; 3])> = one
        .npcs
        .actors
        .iter()
        .filter(|(_, n)| n.type_id == 41 || n.type_id == 1017)
        .map(|(i, n)| (*i, [base[0] + n.tile[0], base[1] + n.tile[1], base[2]]))
        .collect();
    chickens.sort_by_key(|(_, t)| (t[0] - here[0]).abs() + (t[1] - here[1]).abs());
    let started = Instant::now();
    let hits_from = one.npc_hits.len();
    let shots_from = one.projectiles.len();
    let mut chosen = None;
    for (index, tile) in chickens.into_iter().take(4) {
        eprintln!("mageone at {here:?} casts Wind Strike on chicken {index} at {tile:?}");
        // Spell on NPC (239): child, interface, a short the server skips,
        // the NPC index.
        one.send(frame(
            239,
            &[&le16(1), &le16(192), &sa16(0), &la16(index as i32)],
        ))
        .await;
        let end = Instant::now() + Duration::from_secs(20);
        let mut ping = Instant::now();
        while Instant::now() < end
            && !one.npc_hits[hits_from..]
                .iter()
                .any(|(i, _, _)| *i == index)
        {
            one.pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
        }
        if one.npc_hits[hits_from..]
            .iter()
            .any(|(i, _, _)| *i == index)
        {
            chosen = Some(index);
            break;
        }
        one.send(frame(93, &[])).await;
    }
    let index = chosen.unwrap_or_else(|| {
        panic!(
            "a Wind Strike hit mark on a chicken (messages {:?})",
            one.messages
        )
    });
    let runes = |c: &Client, slot: i32| {
        c.containers
            .get(&93)
            .and_then(|c| c.get(&slot))
            .map_or(0, |i| i.1)
    };
    let shots: Vec<_> = one.projectiles[shots_from..]
        .iter()
        .map(|(_, p)| (p.spot, p.target, p.start_height, p.end_height))
        .collect();
    eprintln!(
        "mageone: hit mark on chicken {index} after {:.1} s; projectiles {shots:?}; air {} mind {}; magic {:?}",
        started.elapsed().as_secs_f64(),
        runes(&one, 0),
        runes(&one, 1),
        one.skills.get(&6)
    );
    assert!(
        one.projectiles[shots_from..]
            .iter()
            .any(|(_, p)| p.spot == 91 && p.target == index as i32 + 1),
        "Wind Strike's projectile (91) toward the chicken"
    );
    assert!(runes(&one, 0) < 100, "the cast took air runes");
    assert!(runes(&one, 1) < 100, "the cast took mind runes");
    one.until(Duration::from_secs(5), "magic experience", |c| {
        c.skills.get(&6).is_some_and(|s| s.1 > 37224)
    })
    .await;
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// A saved mage for the effect spells: magic 99, the tutorial complete (so
/// experience is not capped), those runes and a further edit of the save;
/// logged in past the welcome screen with its NPCs in view.
async fn mage(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
    name: &str,
    at: [i32; 3],
    runes: &[(i32, i32, i32)],
    edit: impl FnOnce(&mut Value),
) -> Client {
    write_save_with(
        &saves.join("players"),
        "traceone",
        name,
        at,
        runes,
        |save| {
            save["skills"][6]["static"] = Value::String("99".into());
            save["skills"][6]["dynamic"] = Value::String("99".into());
            save["skills"][6]["experience"] = Value::String("13034431.0".into());
            save.as_object_mut()
                .unwrap()
                .entry("attributes")
                .or_insert_with(|| Value::Array(vec![]))
                .as_array_mut()
                .unwrap()
                .push(
                    serde_json::json!({"key": "tutorial:complete", "type": "bool", "value": true}),
                );
            edit(save);
        },
    );
    let (code, one) = Client::login(address, name).await;
    assert_eq!(code, 2, "{name}'s login");
    let mut one = one.unwrap();
    one.until(Duration::from_secs(10), "the mage's lobby", |c| {
        c.base.is_some() && c.frames.iter().any(|f| f.opcode == 164)
    })
    .await;
    one.send(button(378, 140)).await;
    let count = runes.len();
    one.until(Duration::from_secs(10), "the mage's rebuild", |c| {
        c.base.is_some()
            && !c.updates.is_empty()
            && !c.npcs.actors.is_empty()
            && c.containers.get(&93).is_some_and(|c| c.len() == count)
    })
    .await;
    one
}

/// The NPCs of those types in view, nearest first: (index, tile).
fn nearest_npcs(one: &Client, ids: &[i32]) -> Vec<(usize, [i32; 3])> {
    let base = one.base.unwrap();
    let here = one.position();
    let mut found: Vec<(usize, [i32; 3])> = one
        .npcs
        .actors
        .iter()
        .filter(|(_, n)| ids.contains(&n.type_id))
        .map(|(i, n)| (*i, [base[0] + n.tile[0], base[1] + n.tile[1], base[2]]))
        .collect();
    found.sort_by_key(|(_, t)| (t[0] - here[0]).abs() + (t[1] - here[1]).abs());
    found
}

/// The spell-on-NPC packet (239): the spell's button, the spell book's
/// interface, a short the server skips, the NPC index.
fn spell_on_npc(interface: i32, child: i32, index: usize) -> Frame {
    frame(
        239,
        &[
            &le16(child),
            &le16(interface),
            &sa16(0),
            &la16(index as i32),
        ],
    )
}

/// Casts a spell on the nearest NPCs of those types in turn until its
/// projectile flies toward one; that NPC's index.
async fn cast_until_projectile(
    one: &mut Client,
    ids: &[i32],
    interface: i32,
    child: i32,
    spot: i32,
    what: &str,
) -> usize {
    for (index, tile) in nearest_npcs(one, ids).into_iter().take(5) {
        eprintln!("{}: {what} on NPC {index} at {tile:?}", one.name);
        let from = one.projectiles.len();
        // Only a PING (93) refreshes the 20-second timeout.
        one.send(frame(93, &[])).await;
        one.send(spell_on_npc(interface, child, index)).await;
        let flown = |c: &Client| {
            c.projectiles[from..]
                .iter()
                .any(|(_, p)| p.spot == spot && p.target == index as i32 + 1)
        };
        let end = Instant::now() + Duration::from_secs(12);
        let mut ping = Instant::now();
        while Instant::now() < end && !flown(one) {
            one.pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
        }
        if flown(one) {
            return index;
        }
        eprintln!(
            "{}: no projectile in 12 s (messages {:?})",
            one.name,
            one.messages.iter().rev().take(3).collect::<Vec<_>>()
        );
    }
    panic!(
        "{what}'s projectile ({spot}) toward an NPC (messages {:?})",
        one.messages
    );
}

/// The effect spells (`spells::effects`, world/live/magic.rs), each cast
/// with the spell-on-NPC packet by a saved mage with magic 99 beside
/// Lumbridge's chickens:
///
/// - Confuse (button 2): its projectile (103), its runes gone and exactly
///   its 13 experience (`CurseSpells` gives none for the hit, which its
///   `fireEffect` hides).
/// - Bind (button 12): its projectile (178); `fireEffect` writes
///   `entangleDelay`, so another Bind in the next ticks is answered "You
///   have recently cast a binding spell." and takes no runes.
/// - Claws of Guthix (button 42) with a Guthix staff and a hundred saved
///   casts: the swing runs through `GodSpells.fireEffect` to its hit mark,
///   with its runes and experience.
///
/// What the effects leave in an NPC's levels and timers is checked in
/// process by `live_spell_effects`. The ancient spells are not cast here: a
/// login puts a character without Desert Treasure back on the standard
/// book, and no quest is installed in this world. Teleblock needs a player
/// target.
async fn effects_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    const CHICKENS: [i32; 2] = [41, 1017];
    let coop = [3232, 3294, 0];
    let amount = |c: &Client, slot: i32| {
        c.containers
            .get(&93)
            .and_then(|c| c.get(&slot))
            .map_or(0, |i| i.1)
    };
    let said =
        |c: &Client, from: usize, text: &str| c.messages[from..].iter().any(|(_, m)| m == text);

    // Water, earth, body and nature runes.
    let mut one = mage(
        address,
        saves,
        "hexone",
        coop,
        &[(0, 555, 100), (1, 557, 100), (2, 559, 100), (3, 561, 100)],
        |_| {},
    )
    .await;
    cast_until_projectile(&mut one, &CHICKENS, 192, 2, 103, "Confuse").await;
    one.until(
        Duration::from_secs(5),
        "Confuse's runes and experience",
        |c| amount(c, 2) == 99 && c.skills.get(&6).is_some_and(|s| s.1 == 13_034_431 + 13),
    )
    .await;
    assert_eq!(
        (amount(&one, 0), amount(&one, 1)),
        (97, 98),
        "Confuse's water and earth runes"
    );
    // Bind, then Bind again while entangleDelay runs (tick + 9 + 2). A
    // splash writes no delay, so the next cast is a cast: tried a few times.
    let binding = "You have recently cast a binding spell.";
    let mut refused = false;
    for attempt in 0..5 {
        // The last cast's magic delay, and a binding delay still running.
        one.send(frame(93, &[])).await;
        one.pump(Duration::from_secs(8)).await;
        let index = cast_until_projectile(&mut one, &CHICKENS, 192, 12, 178, "Bind").await;
        let nature = amount(&one, 3);
        let from = one.messages.len();
        // Past the cast's magic delay, inside the binding delay.
        one.send(frame(93, &[])).await;
        one.pump(Duration::from_millis(3600)).await;
        one.send(spell_on_npc(192, 12, index)).await;
        let end = Instant::now() + Duration::from_secs(3);
        while Instant::now() < end && !said(&one, from, binding) {
            one.pump(Duration::from_millis(200)).await;
        }
        if said(&one, from, binding) {
            assert_eq!(amount(&one, 3), nature, "the refused Bind took no runes");
            refused = true;
            eprintln!("hexone: the binding delay answered on attempt {attempt}");
            break;
        }
    }
    assert!(
        refused,
        "a Bind inside entangleDelay is refused (messages {:?})",
        one.messages
    );
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // Claws of Guthix: blood, fire and air runes, the Guthix staff worn
    // and the hundred casts that let it be cast outside the Mage Arena.
    let mut one = mage(
        address,
        saves,
        "godone",
        coop,
        &[(0, 565, 100), (1, 554, 100), (2, 556, 100)],
        |save| {
            save["core_data"]["equipment"] = serde_json::json!([
                {"slot": "3", "id": "2416", "amount": "1", "charge": "1000"}
            ]);
            save["activityData"]["godCasts"] = serde_json::json!(["100", "100", "100"]);
        },
    )
    .await;
    // A chicken can still be in someone else's fight ("Someone else is
    // already fighting this."): the cast that went out is the one that
    // took its runes. A splash shows no hit mark, so a cast is repeated
    // until one lands; the hit mark comes after adjustBattleState, where
    // fireEffect runs.
    let mut casts = 0;
    let mut marked = false;
    for _ in 0..4 {
        let blood = amount(&one, 0);
        let mut cast = None;
        for (index, tile) in nearest_npcs(&one, &CHICKENS).into_iter().take(6) {
            eprintln!("godone: Claws of Guthix on chicken {index} at {tile:?}");
            let hits_from = one.npc_hits.len();
            one.send(frame(93, &[])).await;
            one.send(spell_on_npc(192, 42, index)).await;
            let end = Instant::now() + Duration::from_secs(8);
            while Instant::now() < end && amount(&one, 0) == blood {
                one.pump(Duration::from_millis(200)).await;
            }
            if amount(&one, 0) < blood {
                cast = Some((index, hits_from));
                break;
            }
        }
        let (index, hits_from) = cast.unwrap_or_else(|| {
            panic!(
                "a Claws of Guthix cast on a chicken (messages {:?})",
                one.messages
            )
        });
        casts += 1;
        assert_eq!(
            (amount(&one, 0), amount(&one, 1), amount(&one, 2)),
            (100 - 2 * casts, 100 - casts, 100 - 4 * casts),
            "Claws of Guthix's blood, fire and air runes"
        );
        let hit = |c: &Client| c.npc_hits[hits_from..].iter().any(|(i, _, _)| *i == index);
        let end = Instant::now() + Duration::from_secs(6);
        while Instant::now() < end && !hit(&one) {
            one.pump(Duration::from_millis(200)).await;
        }
        if hit(&one) {
            marked = true;
            break;
        }
    }
    assert!(
        marked,
        "a Claws of Guthix hit mark in {casts} casts (messages {:?})",
        one.messages
    );
    one.until(
        Duration::from_secs(5),
        "Claws of Guthix's experience",
        |c| c.skills.get(&6).is_some_and(|s| s.1 >= 13_034_431 + 35),
    )
    .await;
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// A standard teleport: a saved character in Lumbridge with magic 40 and
/// the runes for Varrock Teleport presses it on the magic tab (192, button
/// 15): the magic tab's handler, SpellListeners.run with ModernListeners'
/// Varrock teleport (requires, sendTeleport), TeleportManager.send with the
/// NORMAL teleport pulse (sounds, the animations, the move at its fourth
/// tick); the character arrives at Varrock's square (3213,3424), the runes
/// are gone and 35 magic experience is added.
async fn teleport_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let at = [3222, 3218, 0];
    write_save_with(
        &players,
        "traceone",
        "teleone",
        at,
        &[(0, 554, 1), (1, 556, 3), (2, 563, 1)],
        |save| {
            save["skills"][6]["static"] = Value::String("40".into());
            save["skills"][6]["dynamic"] = Value::String("40".into());
            save["skills"][6]["experience"] = Value::String("37224.0".into());
            // Before the tutorial is complete addExperience caps a skill
            // at 175 experience.
            save.as_object_mut()
                .unwrap()
                .entry("attributes")
                .or_insert_with(|| Value::Array(vec![]))
                .as_array_mut()
                .unwrap()
                .push(
                    serde_json::json!({"key": "tutorial:complete", "type": "bool", "value": true}),
                );
        },
    );
    let (code, one) = Client::login(address, "teleone").await;
    assert_eq!(code, 2, "teleone's login");
    let mut one = one.unwrap();
    // tutorial:complete: the welcome screen (378) first; its play button.
    one.until(Duration::from_secs(10), "teleone's lobby", |c| {
        c.base.is_some() && c.frames.iter().any(|f| f.opcode == 164)
    })
    .await;
    one.send(button(378, 140)).await;
    one.until(Duration::from_secs(10), "teleone's rebuild", |c| {
        c.base.is_some()
            && !c.updates.is_empty()
            && c.containers.get(&93).is_some_and(|c| c.len() == 3)
    })
    .await;
    assert_eq!(one.position(), at, "teleone's saved location");
    let started = Instant::now();
    one.send(button(192, 15)).await;
    one.until(Duration::from_secs(10), "the arrival in Varrock", |c| {
        c.position() == [3213, 3424, 0]
    })
    .await;
    eprintln!(
        "teleone: in Varrock after {:.1} s; magic {:?}",
        started.elapsed().as_secs_f64(),
        one.skills.get(&6)
    );
    one.until(
        Duration::from_secs(5),
        "the runes gone and the experience",
        |c| {
            c.containers.get(&93).is_some_and(|c| c.is_empty())
                && c.skills.get(&6).is_some_and(|s| s.1 == 37224 + 35)
        },
    )
    .await;
    // A second press with no runes, after the magic delay (five ticks):
    // the rune message, no teleport. SpellUtils.hasRunes walks its cost
    // HashMap in bucket order (563 before 554 and 556): the law rune.
    one.pump(Duration::from_secs(4)).await;
    let from = one.messages.len();
    one.send(button(192, 15)).await;
    one.until(Duration::from_secs(5), "the missing rune message", |c| {
        c.messages[from..]
            .iter()
            .any(|(_, m)| m == "You don't have enough law runes to cast this spell.")
    })
    .await;
    assert_eq!(one.position(), [3213, 3424, 0], "no second teleport");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
    // A teleport cut short by a disconnection: the pulse is stopped at the
    // logout and never runs against the removed player; the world goes on
    // (a later login is served).
    write_save_with(
        &players,
        "teleone",
        "teletwo",
        at,
        &[(0, 554, 1), (1, 556, 3), (2, 563, 1)],
        |_| {},
    );
    let (code, two) = Client::login(address, "teletwo").await;
    assert_eq!(code, 2, "teletwo's login");
    let mut two = two.unwrap();
    two.until(Duration::from_secs(10), "teletwo's lobby", |c| {
        c.base.is_some() && c.frames.iter().any(|f| f.opcode == 164)
    })
    .await;
    two.send(button(378, 140)).await;
    two.until(Duration::from_secs(10), "teletwo's rebuild", |c| {
        !c.updates.is_empty() && c.containers.get(&93).is_some_and(|c| c.len() == 3)
    })
    .await;
    two.send(button(192, 15)).await;
    two.pump(Duration::from_millis(300)).await;
    two.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(4)).await;
    let (code, three) = Client::login(address, "teleone").await;
    assert_eq!(code, 2, "a login after the cut-short teleport");
    three.unwrap().writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// Experience at a level (the `Skills` table) for the spell scenarios' saves.
fn experience_at(level: i32) -> f64 {
    let mut points = 0.0f64;
    let mut output = 0.0f64;
    for lvl in 1..level {
        points += (lvl as f64 + 300.0 * 2f64.powf(lvl as f64 / 7.0)).floor();
        output = (points / 4.0).floor();
    }
    output
}

/// A spell scenario's character: `traceone` at a tile with an inventory,
/// skills at levels (static, dynamic and experience), the tutorial complete
/// (addExperience caps a skill at 175 experience before it) and any other
/// save edits.
fn write_spell_save(
    players: &std::path::Path,
    name: &str,
    at: [i32; 3],
    inventory: &[(i32, i32, i32)],
    levels: &[(usize, i32)],
    edit: impl FnOnce(&mut Value),
) {
    write_save_with(players, "traceone", name, at, inventory, |save| {
        for (skill, level) in levels {
            save["skills"][*skill]["static"] = Value::String(level.to_string());
            save["skills"][*skill]["dynamic"] = Value::String(level.to_string());
            save["skills"][*skill]["experience"] =
                Value::String(format!("{:.1}", experience_at(*level)));
        }
        save.as_object_mut()
            .unwrap()
            .entry("attributes")
            .or_insert_with(|| Value::Array(vec![]))
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({"key": "tutorial:complete", "type": "bool", "value": true}));
        edit(save);
    });
}

/// A login of a character with the tutorial complete: the welcome screen
/// (378), its play button, then the rebuild with the inventory's items.
async fn enter_welcomed(address: std::net::SocketAddr, name: &str, items: usize) -> Client {
    let (code, client) = Client::login(address, name).await;
    assert_eq!(code, 2, "{name}'s login");
    let mut client = client.unwrap();
    client
        .until(Duration::from_secs(10), "the lobby", |c| {
            c.base.is_some() && c.frames.iter().any(|f| f.opcode == 164)
        })
        .await;
    client.send(button(378, 140)).await;
    client
        .until(Duration::from_secs(10), "the rebuild", |c| {
            c.base.is_some()
                && !c.updates.is_empty()
                && c.containers.get(&93).is_some_and(|c| c.len() == items)
        })
        .await;
    client
}

/// A spell on an inventory item (253): the spell's component, the item's
/// slot and id.
fn spell_on_item(interface: i32, child: i32, slot: i32, item: i32) -> Frame {
    frame(
        253,
        &[
            &le16(child),
            &le16(interface),
            &la16(slot),
            &li32(0),
            &sa16(item),
            &sa16(0),
        ],
    )
}

fn inventory_amount(c: &Client, id: i32) -> i32 {
    c.containers
        .get(&93)
        .map(|slots| {
            slots
                .values()
                .filter(|(i, _)| *i == id)
                .map(|(_, a)| *a)
                .sum()
        })
        .unwrap_or(0)
}

/// The standard book's teleports through `world::spells::modern` (the
/// magic tab's NONE listeners). `mtele` (magic 70, in Lumbridge) is refused
/// the Watchtower teleport by the quest framework (`hasRequirement`: the
/// unregistered quest's skill requirements and quest points), teleports to
/// Camelot (the Seers' diary task, the runes and 55.5 experience), casts the
/// home teleport (HomeTeleportHelper's queued script: eighteen stages of
/// animations and graphics, then the arrival at the home location) and gets
/// the Ardougne teleport's dialogue without Plague City's attribute.
/// `mteletwo` has the attribute and the Watchtower requirements: Ardougne,
/// then Watchtower.
async fn modern_teleports_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let lumbridge = [3222, 3218, 0];
    write_spell_save(
        &players,
        "mtele",
        lumbridge,
        &[(0, 556, 5), (1, 563, 1)],
        &[(6, 70)],
        |_| {},
    );
    let mut one = enter_welcomed(address, "mtele", 2).await;
    let magic = one.skills.get(&6).map(|s| s.1).unwrap_or(0);
    assert_eq!(magic, experience_at(70) as i32, "mtele's magic experience");
    let from = one.messages.len();
    one.send(button(192, 37)).await;
    one.until(Duration::from_secs(5), "the Watchtower requirement", |c| {
        c.messages[from..]
            .iter()
            .any(|(_, m)| m == "You need the pre-reqs for Watchtower to access this.")
    })
    .await;
    one.pump(Duration::from_secs(1)).await;
    assert_eq!(one.position(), lumbridge, "no Watchtower teleport");
    assert_eq!(inventory_amount(&one, 563), 1, "the law rune kept");
    one.send(button(192, 26)).await;
    one.until(Duration::from_secs(10), "the arrival in Camelot", |c| {
        c.position() == [2758, 3478, 0]
    })
    .await;
    one.until(
        Duration::from_secs(5),
        "Camelot's runes and experience",
        |c| {
            c.containers.get(&93).is_some_and(|c| c.is_empty())
                && c.skills.get(&6).is_some_and(|s| s.1 == magic + 55)
        },
    )
    .await;
    // The magic delay (five ticks), then the home teleport: eighteen
    // stages a tick apart, the arrival on the nineteenth.
    one.pump(Duration::from_secs(4)).await;
    let started = Instant::now();
    one.send(button(192, 0)).await;
    one.until(
        Duration::from_secs(20),
        "the home teleport's arrival",
        |c| c.position() == lumbridge,
    )
    .await;
    let took = started.elapsed().as_secs_f64();
    eprintln!("mtele: home after {took:.1} s");
    assert!(took > 8.0, "the home teleport's stages ({took:.1} s)");
    one.pump(Duration::from_secs(4)).await;
    let texts = one.texts.len();
    one.send(button(192, 32)).await;
    one.until(Duration::from_secs(5), "the Ardougne dialogue", |c| {
        c.texts[texts..]
            .iter()
            .any(|(_, _, t)| t.contains("You haven't learnt how to cast this spell yet"))
    })
    .await;
    assert_eq!(one.position(), lumbridge, "no Ardougne teleport");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    write_spell_save(
        &players,
        "mteletwo",
        lumbridge,
        &[(0, 555, 2), (1, 563, 4), (2, 557, 2)],
        &[(6, 70), (14, 40), (15, 14), (16, 25), (17, 15)],
        |save| {
            save["attributes"].as_array_mut().unwrap().push(
                serde_json::json!({"key": "Ardougne:teleport", "type": "bool", "value": true}),
            );
            // Watchtower is not a registered quest: its skill requirements
            // and five quest points (Goblin Diplomacy's, recomputed by
            // syncPoints at the login).
            save["quests"]["questStages"]
                .as_array_mut()
                .expect("the save's quest stages")
                .push(serde_json::json!({"questId": "20", "questStage": "100"}));
        },
    );
    let mut two = enter_welcomed(address, "mteletwo", 3).await;
    two.send(button(192, 32)).await;
    two.until(Duration::from_secs(10), "the arrival in Ardougne", |c| {
        c.position() == [2662, 3307, 0]
    })
    .await;
    two.pump(Duration::from_secs(4)).await;
    two.send(button(192, 37)).await;
    two.until(
        Duration::from_secs(10),
        "the arrival at the Watchtower",
        |c| c.position() == [2549, 3112, 0],
    )
    .await;
    two.until(Duration::from_secs(5), "the runes used", |c| {
        c.containers.get(&93).is_some_and(|c| c.is_empty())
    })
    .await;
    two.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// Low and high level alchemy through `world::spells::modern` (the
/// spell-on-item packet, 253): `malch` (magic 70) casts low alchemy on an
/// iron dagger and high alchemy on a steel dagger: each goes for coins (the
/// definition's alchemy value), with the runes and 31 and 65 experience.
/// Alchemy on the coins is refused ("already gold") and uses no runes.
async fn alchemy_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_spell_save(
        &players,
        "malch",
        [3222, 3218, 0],
        &[(0, 554, 11), (1, 561, 3), (2, 1203, 1), (3, 1207, 1)],
        &[(6, 70)],
        |_| {},
    );
    let mut one = enter_welcomed(address, "malch", 4).await;
    let magic = one.skills.get(&6).map(|s| s.1).unwrap_or(0);
    one.send(spell_on_item(192, 13, 2, 1203)).await;
    one.until(Duration::from_secs(5), "the low alchemy", |c| {
        c.slot_of(93, 1203).is_none()
            && inventory_amount(c, 995) > 0
            && inventory_amount(c, 554) == 8
            && inventory_amount(c, 561) == 2
            && c.skills.get(&6).is_some_and(|s| s.1 == magic + 31)
    })
    .await;
    let low = inventory_amount(&one, 995);
    eprintln!("malch: low alchemy gave {low} coins");
    one.pump(Duration::from_secs(4)).await;
    one.send(spell_on_item(192, 34, 3, 1207)).await;
    one.until(Duration::from_secs(5), "the high alchemy", |c| {
        c.slot_of(93, 1207).is_none()
            && inventory_amount(c, 995) > low
            && inventory_amount(c, 554) == 3
            && inventory_amount(c, 561) == 1
            && c.skills.get(&6).is_some_and(|s| s.1 == magic + 31 + 65)
    })
    .await;
    eprintln!(
        "malch: high alchemy gave {} coins",
        inventory_amount(&one, 995) - low
    );
    one.pump(Duration::from_secs(4)).await;
    let coins_slot = one.slot_of(93, 995).expect("the coins");
    let from = one.messages.len();
    one.send(spell_on_item(192, 13, coins_slot, 995)).await;
    one.until(Duration::from_secs(5), "the coins refused", |c| {
        c.messages[from..]
            .iter()
            .any(|(_, m)| m == "You can't alchemize something that's already gold!")
    })
    .await;
    one.pump(Duration::from_secs(1)).await;
    assert_eq!(
        inventory_amount(&one, 554),
        3,
        "no fire runes used on coins"
    );
    assert_eq!(
        inventory_amount(&one, 561),
        1,
        "no nature rune used on coins"
    );
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// Superheat item through `world::spells::modern` and the smelting pulse:
/// `mheat` (magic 70, smithing 20) superheats an iron ore (an iron bar
/// every time, 12.5 smithing and 53 magic experience) and a copper ore with
/// a tin ore (a bronze bar); a gold ore at smithing 20 gets the level
/// message and keeps its runes.
async fn superheat_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_spell_save(
        &players,
        "mheat",
        [3222, 3218, 0],
        &[
            (0, 554, 12),
            (1, 561, 3),
            (2, 440, 1),
            (3, 436, 1),
            (4, 438, 1),
            (5, 444, 1),
        ],
        &[(6, 70), (13, 20)],
        |_| {},
    );
    let mut one = enter_welcomed(address, "mheat", 6).await;
    let magic = one.skills.get(&6).map(|s| s.1).unwrap_or(0);
    let smithing = one.skills.get(&13).map(|s| s.1).unwrap_or(0);
    one.send(spell_on_item(192, 25, 2, 440)).await;
    one.until(Duration::from_secs(5), "the iron bar", |c| {
        c.slot_of(93, 440).is_none()
            && c.slot_of(93, 2351).is_some()
            && inventory_amount(c, 554) == 8
            && c.skills.get(&6).is_some_and(|s| s.1 == magic + 53)
            && c.skills.get(&13).is_some_and(|s| s.1 == smithing + 12)
    })
    .await;
    one.pump(Duration::from_secs(4)).await;
    one.send(spell_on_item(192, 25, 3, 436)).await;
    one.until(Duration::from_secs(5), "the bronze bar", |c| {
        c.slot_of(93, 436).is_none()
            && c.slot_of(93, 438).is_none()
            && c.slot_of(93, 2349).is_some()
            && inventory_amount(c, 554) == 4
    })
    .await;
    one.pump(Duration::from_secs(4)).await;
    let from = one.messages.len();
    one.send(spell_on_item(192, 25, 5, 444)).await;
    one.until(Duration::from_secs(5), "the smithing level message", |c| {
        c.messages[from..]
            .iter()
            .any(|(_, m)| m == "You need a smithing level of 40 to superheat that ore.")
    })
    .await;
    one.pump(Duration::from_secs(1)).await;
    assert!(one.slot_of(93, 444).is_some(), "the gold ore kept");
    assert_eq!(inventory_amount(&one, 554), 4, "no runes for the gold ore");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// Bones to bananas through `world::spells::modern` from the magic tab:
/// `mbones` (magic 70) turns its three bones into bananas in their slots,
/// with the runes and 25 experience.
async fn bones_to_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_spell_save(
        &players,
        "mbones",
        [3222, 3218, 0],
        &[
            (0, 557, 2),
            (1, 555, 2),
            (2, 561, 1),
            (3, 526, 1),
            (4, 526, 1),
            (5, 526, 1),
        ],
        &[(6, 70)],
        |_| {},
    );
    let mut one = enter_welcomed(address, "mbones", 6).await;
    let magic = one.skills.get(&6).map(|s| s.1).unwrap_or(0);
    one.send(button(192, 9)).await;
    one.until(Duration::from_secs(5), "the bananas", |c| {
        c.containers.get(&93).is_some_and(|slots| {
            slots.len() == 3 && (3..6).all(|slot| slots.get(&slot) == Some(&(1963, 1)))
        }) && c.skills.get(&6).is_some_and(|s| s.1 == magic + 25)
    })
    .await;
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// Jewellery enchanting through `world::spells::plugins` (EnchantSpell, the
/// spell-on-item packet, 253): `mench` (magic 70) enchants a sapphire ring
/// into a ring of recoil in its slot (a cosmic and a water rune, 17.5
/// experience) and a dragonstone amulet into an amulet of glory (level 68:
/// a cosmic, fifteen water and fifteen earth runes, 78 experience). The
/// sapphire spell on a bronze dagger is refused and uses no runes.
async fn enchant_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_spell_save(
        &players,
        "mench",
        [3222, 3218, 0],
        &[
            (0, 564, 3),
            (1, 555, 17),
            (2, 557, 15),
            (3, 1637, 1),
            (4, 1702, 1),
            (5, 1205, 1),
        ],
        &[(6, 70)],
        |_| {},
    );
    let mut one = enter_welcomed(address, "mench", 6).await;
    let magic = one.skills.get(&6).map(|s| s.1).unwrap_or(0);
    one.send(spell_on_item(192, 5, 3, 1637)).await;
    one.until(Duration::from_secs(5), "the ring of recoil", |c| {
        c.containers
            .get(&93)
            .is_some_and(|slots| slots.get(&3) == Some(&(2550, 1)))
            && inventory_amount(c, 564) == 2
            && inventory_amount(c, 555) == 16
            && c.skills.get(&6).is_some_and(|s| s.1 == magic + 17)
    })
    .await;
    one.pump(Duration::from_secs(2)).await;
    one.send(spell_on_item(192, 51, 4, 1702)).await;
    one.until(Duration::from_secs(5), "the amulet of glory", |c| {
        c.containers
            .get(&93)
            .is_some_and(|slots| slots.get(&4) == Some(&(1704, 1)))
            && inventory_amount(c, 564) == 1
            && inventory_amount(c, 555) == 1
            && inventory_amount(c, 557) == 0
    })
    .await;
    one.pump(Duration::from_secs(2)).await;
    let from = one.messages.len();
    one.send(spell_on_item(192, 5, 5, 1205)).await;
    one.until(Duration::from_secs(5), "the dagger refused", |c| {
        c.messages[from..]
            .iter()
            .any(|(_, m)| m == "You can't use this spell on this item.")
    })
    .await;
    one.pump(Duration::from_secs(1)).await;
    assert!(one.slot_of(93, 1205).is_some(), "the dagger kept");
    assert_eq!(
        inventory_amount(&one, 564),
        1,
        "no cosmic rune for the dagger"
    );
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// Crossbow bolt enchanting through `world::spells::plugins`:
/// `mbolts` (magic 70) casts Enchant Crossbow Bolt from the magic tab
/// (EnchantCrossbowSpell opens 432) and picks the opal bolts (button 14):
/// BoltEnchantingInterface closes the interface and its pulse turns ten of
/// the fifteen opal bolts into enchanted opal bolts a tick later, with a
/// cosmic and two air runes and 9 experience. The second pick enchants the
/// last five; a third has no bolts left.
async fn bolts_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_spell_save(
        &players,
        "mbolts",
        [3222, 3218, 0],
        &[(0, 564, 3), (1, 556, 6), (2, 879, 15)],
        &[(6, 70)],
        |_| {},
    );
    let mut one = enter_welcomed(address, "mbolts", 3).await;
    let magic = one.skills.get(&6).map(|s| s.1).unwrap_or(0);
    one.send(button(192, 3)).await;
    one.pump(Duration::from_secs(2)).await;
    one.send(button(432, 14)).await;
    one.until(Duration::from_secs(5), "ten enchanted opal bolts", |c| {
        inventory_amount(c, 879) == 5
            && inventory_amount(c, 9236) == 10
            && inventory_amount(c, 564) == 2
            && inventory_amount(c, 556) == 4
            && c.skills.get(&6).is_some_and(|s| s.1 == magic + 9)
    })
    .await;
    one.pump(Duration::from_secs(2)).await;
    one.send(button(192, 3)).await;
    one.pump(Duration::from_secs(2)).await;
    one.send(button(432, 14)).await;
    one.until(Duration::from_secs(5), "the last five", |c| {
        inventory_amount(c, 879) == 0
            && inventory_amount(c, 9236) == 15
            && inventory_amount(c, 564) == 1
            && inventory_amount(c, 556) == 2
    })
    .await;
    one.pump(Duration::from_secs(2)).await;
    let from = one.messages.len();
    one.send(button(192, 3)).await;
    one.pump(Duration::from_secs(2)).await;
    one.send(button(432, 14)).await;
    one.until(Duration::from_secs(5), "no bolts left", |c| {
        c.messages[from..]
            .iter()
            .any(|(_, m)| m == "You don't have any bolts to enchant.")
    })
    .await;
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// Charge through `world::spells::plugins` and the SpellCharge timer:
/// `mcharge` (magic 80) casts Charge from the magic tab ("You feel charged
/// with magic power.", three fire, blood and air runes, 180 experience);
/// a second cast meets the `charge_cast` lock and keeps its runes. The
/// logout saves the timer (`core_data.timers["magic:spellcharge"]`).
/// `mfade` logs in with five ticks of charge left: the parsed timer runs
/// and the charge fades with its message.
async fn charge_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_spell_save(
        &players,
        "mcharge",
        [3222, 3218, 0],
        &[(0, 554, 6), (1, 565, 6), (2, 556, 6)],
        &[(6, 80)],
        |_| {},
    );
    let mut one = enter_welcomed(address, "mcharge", 3).await;
    let magic = one.skills.get(&6).map(|s| s.1).unwrap_or(0);
    let from = one.messages.len();
    one.send(button(192, 58)).await;
    one.until(Duration::from_secs(5), "the charge", |c| {
        c.messages[from..]
            .iter()
            .any(|(_, m)| m == "You feel charged with magic power.")
            && inventory_amount(c, 554) == 3
            && inventory_amount(c, 565) == 3
            && inventory_amount(c, 556) == 3
            && c.skills.get(&6).is_some_and(|s| s.1 == magic + 180)
    })
    .await;
    one.pump(Duration::from_secs(4)).await;
    let from = one.messages.len();
    one.send(button(192, 58)).await;
    one.until(Duration::from_secs(5), "the recharge wait", |c| {
        c.messages[from..]
            .iter()
            .any(|(_, m)| m == "You need to wait for the spell to recharge.")
    })
    .await;
    one.pump(Duration::from_secs(1)).await;
    assert_eq!(
        inventory_amount(&one, 565),
        3,
        "no runes for the second cast"
    );
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(3)).await;
    let text = std::fs::read_to_string(players.join("mcharge.json")).expect("mcharge's save");
    let save: Value = serde_json::from_str(&text).expect("mcharge's save as JSON");
    assert!(
        save["core_data"]["timers"]["magic:spellcharge"]["ticksLeft"].is_string(),
        "the saved charge timer: {}",
        save["core_data"]["timers"]
    );

    write_spell_save(
        &players,
        "mfade",
        [3222, 3218, 0],
        &[],
        &[(6, 80)],
        |save| {
            save["core_data"]["timers"]["magic:spellcharge"] =
                serde_json::json!({"ticksLeft": "5"});
        },
    );
    let mut two = enter_welcomed(address, "mfade", 0).await;
    two.until(Duration::from_secs(10), "the charge fading", |c| {
        c.messages
            .iter()
            .any(|(_, m)| m == "Your magical charge fades away.")
    })
    .await;
    two.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// Telekinetic grab through `world::spells::plugins` (the spell on a
/// ground item, packet 73): `mgrab` (magic 70) drops a bronze dagger,
/// walks three tiles away and grabs it: the projectile, then the grab
/// pulse (a delay of 2 + distance / 2 ticks) puts the dagger back in the
/// inventory and destroys the ground item, with an air and a law rune and
/// 43 experience.
async fn telegrab_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let at = [3222, 3218, 0];
    write_spell_save(
        &players,
        "mgrab",
        at,
        &[(0, 556, 2), (1, 563, 2), (2, 1205, 1)],
        &[(6, 70)],
        |_| {},
    );
    let mut one = enter_welcomed(address, "mgrab", 3).await;
    let magic = one.skills.get(&6).map(|s| s.1).unwrap_or(0);
    one.send(item_option5(1205, 2)).await;
    one.until(Duration::from_secs(5), "the dropped dagger", |c| {
        c.slot_of(93, 1205).is_none() && c.ground_ids(at).contains(&1205)
    })
    .await;
    let away = [at[0] + 3, at[1], at[2]];
    one.send(actions::worldspace_walk(away[0], away[1], false))
        .await;
    one.until(Duration::from_secs(10), "the walk away", |c| {
        c.position() == away
    })
    .await;
    let from = one.frames.len();
    one.send(spell_on_ground(192, 19, 1205, at[0], at[1])).await;
    one.until(Duration::from_secs(8), "the grabbed dagger", |c| {
        c.slot_of(93, 1205).is_some()
            && !c.ground_ids(at).contains(&1205)
            && inventory_amount(c, 556) == 1
            && inventory_amount(c, 563) == 1
            && c.skills.get(&6).is_some_and(|s| s.1 == magic + 43)
    })
    .await;
    assert_eq!(one.position(), away, "the grab does not walk");
    // The end graphic (144) at the item's tile: PositionedGraphic's 17.
    assert!(
        one.frames[from..]
            .iter()
            .any(|f| f.opcode == 17 && f.payload.get(1..3) == Some(&[0, 144][..])),
        "the positioned end graphic"
    );
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// Bounty locate through `world::spells::plugins` from the magic tab:
/// Bounty Hunter is not ported, so no player has the activity's extension
/// and `mbounty` (magic 70) gets the craters message; the runes stay.
async fn bounty_locate_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_spell_save(
        &players,
        "mbounty",
        [3222, 3218, 0],
        &[(0, 556, 1), (1, 554, 1), (2, 563, 1)],
        &[(6, 70)],
        |_| {},
    );
    let mut one = enter_welcomed(address, "mbounty", 3).await;
    let from = one.messages.len();
    one.send(button(192, 60)).await;
    one.until(Duration::from_secs(5), "the craters message", |c| {
        c.messages[from..]
            .iter()
            .any(|(_, m)| m == "You can only use this spell in the Bounty Hunter craters.")
    })
    .await;
    one.pump(Duration::from_secs(1)).await;
    assert_eq!(inventory_amount(&one, 563), 1, "the law rune kept");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// Charge Air Orb at the Obelisk of Air (2152 at 3088,3569) through
/// `world::spells::modern`: `morb` (magic 70) casts the spell on the
/// obelisk from four tiles south, inside its walled yard (the wall at
/// y 3564 blocks sight from outside). SpellListeners.run's movement pulse
/// walks until the obelisk's centre is within three tiles and in sight, then
/// faces it and runs chargeOrb: the skill dialogue (309) offers the air
/// orb, and "Make All" (child 3, which DialogueInterpreter hands on as
/// button 2: `calculateMaxAmount`, the two unpowered
/// orbs) queues the casting script, which charges both orbs six ticks
/// apart (three cosmic and thirty air runes and 76 experience each).
async fn charge_orb_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let start = [3088, 3565, 0];
    write_spell_save(
        &players,
        "morb",
        start,
        &[(0, 564, 6), (1, 556, 60), (2, 567, 1), (3, 567, 1)],
        &[(6, 70)],
        |_| {},
    );
    let mut one = enter_welcomed(address, "morb", 4).await;
    let magic = one.skills.get(&6).map(|s| s.1).unwrap_or(0);
    let texts = one.texts.len();
    one.send(spell_on_scenery(192, 49, 2152, 3088, 3569)).await;
    one.until_pinging(Duration::from_secs(20), "the orb dialogue", |c| {
        c.texts[texts..]
            .iter()
            .any(|(_, at, t)| *at == (309 << 16) | 6 && t.contains("Air orb"))
    })
    .await;
    let here = one.position();
    assert!(
        here != start && (3569 - here[1]).abs() <= 3,
        "walked into range: {here:?}"
    );
    one.send(continue_option(309, 3)).await;
    one.until_pinging(Duration::from_secs(30), "two air orbs", |c| {
        inventory_amount(c, 573) == 2
            && inventory_amount(c, 567) == 0
            && inventory_amount(c, 564) == 0
            && inventory_amount(c, 556) == 0
            && c.skills.get(&6).is_some_and(|s| s.1 == magic + 152)
    })
    .await;
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// Combat against an NPC: a saved character in the
/// Lumbridge chicken pen toggles Thick Skin on the prayer tab (interface
/// 271, button 5: varp 83 = 1), then uses Attack (NPC option 2, opcode 3)
/// on the nearest chicken: AttackListener, CombatPulse with the melee swing
/// handler, the impact pulse and ImpactHandler; the hit marks arrive in the
/// NPC update's mask blocks, the chicken dies (DeathTask) and its drop table
/// leaves bones (526) on the ground where it died.
async fn combat_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let at = [3232, 3294, 0];
    // Attack and strength 40 (the kill takes a few swings, not minutes).
    write_save_with(&players, "traceone", "fightone", at, &[], |save| {
        for skill in [0, 2] {
            save["skills"][skill]["static"] = Value::String("40".into());
            save["skills"][skill]["dynamic"] = Value::String("40".into());
            save["skills"][skill]["experience"] = Value::String("37224.0".into());
        }
    });
    let (code, one) = Client::login(address, "fightone").await;
    assert_eq!(code, 2, "fightone's login");
    let mut one = one.unwrap();
    one.until(Duration::from_secs(10), "fightone's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty() && !c.npcs.actors.is_empty()
    })
    .await;
    // The prayer tab: Thick Skin.
    let mut payload = ((271i32 << 16) | 5).to_be_bytes().to_vec();
    payload.extend((-1i16).to_be_bytes());
    let thick_skin = {
        let mut wire = vec![];
        updates::varp(83, 1)
            .write(Direction::ServerToClient, None, &mut wire)
            .unwrap();
        wire
    };
    let from = one.frames.len();
    one.send(Frame {
        opcode: 155,
        payload,
    })
    .await;
    one.until(Duration::from_secs(10), "Thick Skin's varp", |c| {
        c.frames[from..].iter().any(|f| {
            let mut wire = vec![];
            f.write(Direction::ServerToClient, None, &mut wire).unwrap();
            wire == thick_skin
        })
    })
    .await;
    eprintln!("fightone: Thick Skin toggled on (varp 83 = 1)");
    // The nearest chickens, in order: a chicken the pen's fence keeps out of
    // reach times the combat pulse out, and the next one is tried.
    let base = one.base.unwrap();
    let here = one.position();
    let mut chickens: Vec<(usize, i32, [i32; 3])> = one
        .npcs
        .actors
        .iter()
        .filter(|(_, n)| n.type_id == 41 || n.type_id == 1017)
        .map(|(i, n)| {
            (
                *i,
                n.type_id,
                [base[0] + n.tile[0], base[1] + n.tile[1], base[2]],
            )
        })
        .collect();
    chickens.sort_by_key(|(_, _, t)| (t[0] - here[0]).abs() + (t[1] - here[1]).abs());
    let started = Instant::now();
    let hits_from = one.npc_hits.len();
    let mut chosen = None;
    for (index, id, tile) in chickens.into_iter().take(4) {
        eprintln!("fightone at {here:?} attacks chicken {index} ({id}) at {tile:?}");
        one.send(frame(3, &[&la16(index as i32)])).await;
        let end = Instant::now() + Duration::from_secs(20);
        let mut ping = Instant::now();
        while Instant::now() < end
            && !one.npc_hits[hits_from..]
                .iter()
                .any(|(i, _, _)| *i == index)
        {
            one.pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
        }
        if one.npc_hits[hits_from..]
            .iter()
            .any(|(i, _, _)| *i == index)
        {
            chosen = Some((index, id));
            break;
        }
        one.send(frame(93, &[])).await;
    }
    let (index, id) = chosen.expect("a hit mark on a chicken");
    let first = one.npc_hits[hits_from..]
        .iter()
        .find(|(i, _, _)| *i == index)
        .copied()
        .unwrap();
    eprintln!(
        "fightone: hit mark on chicken {index} ({id}) after {:.1} s: damage {} type {}",
        started.elapsed().as_secs_f64(),
        first.1,
        first.2
    );
    // The chicken dies (the NPC update removes it while it waits to
    // respawn); the last tile it stood on holds the drop (bones always).
    let mut last = [0, 0, 0];
    let end = Instant::now() + Duration::from_secs(90);
    let mut ping = Instant::now();
    loop {
        if let Some(n) = one.npcs.actors.get(&index) {
            last = [base[0] + n.tile[0], base[1] + n.tile[1], base[2]];
        }
        if one.ground_ids(last).contains(&526) {
            break;
        }
        assert!(
            Instant::now() < end,
            "fightone: no bones where the chicken died"
        );
        if ping.elapsed() > Duration::from_secs(5) {
            one.send(frame(93, &[])).await;
            ping = Instant::now();
        }
        one.pump(Duration::from_millis(200)).await;
    }
    let hits: Vec<_> = one.npc_hits[hits_from..]
        .iter()
        .filter(|(i, _, _)| *i == index)
        .map(|(_, d, k)| (*d, *k))
        .collect();
    eprintln!(
        "fightone: the chicken died after {:.1} s; hit marks {hits:?}; bones (526) on the ground at {last:?}: {:?}",
        started.elapsed().as_secs_f64(),
        one.ground_ids(last)
    );
    // Hitpoints experience (hit * 1.33) above a new character's 1154.
    let hitpoints_xp = one.skills.get(&3).map(|s| s.1).unwrap_or(0);
    eprintln!("fightone: hitpoints experience {hitpoints_xp} after the kill");
    assert!(hitpoints_xp > 1154, "hitpoints experience from the hits");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// Attacks the nearest NPC of `ids` (option 2, Attack) until one takes a
/// hit, trying up to four; answers its index.
async fn attack_nearest(one: &mut Client, ids: &[i32], what: &str) -> usize {
    let base = one.base.unwrap();
    let here = one.position();
    let mut found: Vec<(usize, [i32; 3])> = one
        .npcs
        .actors
        .iter()
        .filter(|(_, n)| ids.contains(&n.type_id))
        .map(|(i, n)| (*i, [base[0] + n.tile[0], base[1] + n.tile[1], base[2]]))
        .collect();
    found.sort_by_key(|(_, t)| (t[0] - here[0]).abs() + (t[1] - here[1]).abs());
    let hits_from = one.npc_hits.len();
    for (index, tile) in found.into_iter().take(4) {
        eprintln!("{}: attacks {what} {index} at {tile:?}", one.name);
        one.send(frame(3, &[&la16(index as i32)])).await;
        let end = Instant::now() + Duration::from_secs(20);
        let mut ping = Instant::now();
        while Instant::now() < end
            && !one.npc_hits[hits_from..]
                .iter()
                .any(|(i, _, _)| *i == index)
        {
            one.pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
        }
        if one.npc_hits[hits_from..]
            .iter()
            .any(|(i, _, _)| *i == index)
        {
            return index;
        }
        one.send(frame(93, &[])).await;
    }
    panic!("{}: no hit mark on a {what}", one.name);
}

/// NPC subclasses: `ratone` kills a rat (47) west of Draynor, a `RatNPC`
/// the start-up constructed, with Witch's Potion started in its save (stage
/// 10): the death task's stop reaches RatNPC's `finalizeDeath`
/// (world/npc_classes through the live world's virtual dispatch: the base
/// death with its drop, then the quest check against the persisted quest
/// stage) and the rat tail (300) lies where the rat died.
async fn subclass_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let at = [3077, 3281, 0];
    write_save_with(&players, "traceone", "ratone", at, &[], |save| {
        for skill in [0, 2] {
            save["skills"][skill]["static"] = Value::String("40".into());
            save["skills"][skill]["dynamic"] = Value::String("40".into());
            save["skills"][skill]["experience"] = Value::String("37224.0".into());
        }
        // Witch's Potion (quest index 31) started: stage 10.
        save["quests"]["questStages"] = serde_json::json!([{"questId": "31", "questStage": "10"}]);
    });
    let (code, one) = Client::login(address, "ratone").await;
    assert_eq!(code, 2, "ratone's login");
    let mut one = one.unwrap();
    one.until(Duration::from_secs(10), "ratone's rats", |c| {
        c.base.is_some() && c.npcs.actors.values().any(|n| n.type_id == 47)
    })
    .await;
    let started = Instant::now();
    let index = attack_nearest(&mut one, &[47], "rat").await;
    let base = one.base.unwrap();
    let mut last = [0, 0, 0];
    let end = Instant::now() + Duration::from_secs(90);
    let mut ping = Instant::now();
    loop {
        if let Some(n) = one.npcs.actors.get(&index) {
            last = [base[0] + n.tile[0], base[1] + n.tile[1], base[2]];
        }
        if one.ground_ids(last).contains(&300) {
            break;
        }
        assert!(
            Instant::now() < end,
            "ratone: no rat tail where the rat died"
        );
        if ping.elapsed() > Duration::from_secs(5) {
            one.send(frame(93, &[])).await;
            ping = Instant::now();
        }
        one.pump(Duration::from_millis(200)).await;
    }
    eprintln!(
        "ratone: the rat (RatNPC) died after {:.1} s; RatNPC's rat tail (300) with Witch's Potion at stage 10, ground at {last:?}: {:?}",
        started.elapsed().as_secs_f64(),
        one.ground_ids(last)
    );
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// Dragons: `dragonone` (Hitpoints, Defence, Attack and Strength 99) attacks
/// a green dragon of the west wilderness (2982,3618; a ChromaticDragonNPC
/// the start-up constructed). The dragon's swing handler is its
/// `combatAction` (MultiSwingHandler, world/dragonfire); when it picks the
/// dragonfire attack the breath's maximum is `calculateDragonfireMaxHit`
/// and the player reads "You are horribly burnt by the fiery breath."
async fn dragon_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let at = [2980, 3615, 0];
    write_save_with(&players, "traceone", "dragonone", at, &[], |save| {
        for skill in [0, 1, 2, 3] {
            save["skills"][skill]["static"] = Value::String("99".into());
            save["skills"][skill]["dynamic"] = Value::String("99".into());
            save["skills"][skill]["experience"] = Value::String("13034431.0".into());
        }
        save["skills"][3]["lifepoints"] = Value::String("99".into());
    });
    let (code, one) = Client::login(address, "dragonone").await;
    assert_eq!(code, 2, "dragonone's login");
    let mut one = one.unwrap();
    let green = [941, 4677, 4678, 4679, 4680];
    one.until(Duration::from_secs(10), "dragonone's green dragons", |c| {
        c.base.is_some() && c.npcs.actors.values().any(|n| green.contains(&n.type_id))
    })
    .await;
    let started = Instant::now();
    attack_nearest(&mut one, &green, "green dragon").await;
    let burnt = "You are horribly burnt by the fiery breath.";
    one.until_pinging(Duration::from_secs(120), "the dragon's breath", |c| {
        c.messages.iter().any(|(_, m)| m == burnt)
    })
    .await;
    eprintln!(
        "dragonone: the green dragon breathed fire after {:.1} s (hitpoints {:?})",
        started.elapsed().as_secs_f64(),
        one.skills.get(&3)
    );
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// NPC aggression: a saved character (combat level 3) next to the giant
/// rats (86, aggressive, combat 3) of the Lumbridge swamp:
/// `AggressiveHandler.selectTarget` picks it and the rat's combat pulse
/// hits it; the hit mark arrives in the player's own update (a miss: the
/// character has not completed the tutorial, so `handleImpact` queues MISS).
async fn aggression_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let at = [3196, 3206, 0];
    // The test accounts are administrators (the development configuration):
    // AggressiveHandler passes an administrator over unless the
    // allow_admin_aggression attribute is set.
    write_save_with(&players, "traceone", "ratbait", at, &[], |save| {
        let list = save
            .as_object_mut()
            .unwrap()
            .entry("attributes")
            .or_insert_with(|| Value::Array(vec![]));
        list.as_array_mut().unwrap().push(
            serde_json::json!({"key": "allow_admin_aggression", "type": "bool", "value": true}),
        );
    });
    let (code, one) = Client::login(address, "ratbait").await;
    assert_eq!(code, 2, "ratbait's login");
    let mut one = one.unwrap();
    let started = Instant::now();
    one.until(Duration::from_secs(10), "ratbait's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    // The local player's own mask block (the decoder's SELF entry).
    let me = players::SELF;
    one.until_pinging(Duration::from_secs(90), "a hit mark on ratbait", |c| {
        c.updates.iter().any(|(_, u)| {
            u.extended.iter().any(|e| {
                e.index == me
                    && e.fields
                        .iter()
                        .any(|f| matches!(f, players::Field::Hit { .. }))
            })
        })
    })
    .await;
    let hit = one
        .updates
        .iter()
        .flat_map(|(_, u)| &u.extended)
        .filter(|e| e.index == me)
        .flat_map(|e| &e.fields)
        .find_map(|f| match f {
            players::Field::Hit { damage, kind, bar } => Some((*damage, *kind, *bar)),
            _ => None,
        })
        .unwrap();
    eprintln!(
        "ratbait: attacked by an aggressive NPC after {:.1} s: hit mark {hit:?}",
        started.elapsed().as_secs_f64()
    );
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// Block animations (Properties.updateDefenceAnimation, installed at the
/// equipment listener's refresh and update): `blockone` logs in wielding a
/// bronze dagger (1205, whose item configuration gives defence_anim 378) by
/// the aggressive rats of the aggression scenario; a hit on it comes with
/// animation 378 in its own mask block, not the Properties default 404.
/// Then it wields a wooden shield (1171, no defence_anim) from its
/// inventory: the shield slot wins and the next hits come with 1156, the
/// original's fallback for a shield without one.
async fn block_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let at = [3196, 3206, 0];
    write_save_with(
        &players,
        "traceone",
        "blockone",
        at,
        &[(0, 1171, 1)],
        |save| {
            save["core_data"]["equipment"] =
                serde_json::json!([{"slot": "3", "id": "1205", "amount": "1", "charge": "1000"}]);
            let list = save
                .as_object_mut()
                .unwrap()
                .entry("attributes")
                .or_insert_with(|| Value::Array(vec![]));
            list.as_array_mut().unwrap().push(
                serde_json::json!({"key": "allow_admin_aggression", "type": "bool", "value": true}),
            );
        },
    );
    let (code, one) = Client::login(address, "blockone").await;
    assert_eq!(code, 2, "blockone's login");
    let mut one = one.unwrap();
    one.until(Duration::from_secs(10), "blockone's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let me = players::SELF;
    // The animations and hit marks in blockone's own mask blocks, in order
    // (the block is the defender's animation of visualizeImpact; the hit
    // mark comes with the impact, not necessarily in the same block).
    let blocks = |c: &Client, from: usize| -> Vec<String> {
        c.updates[from..]
            .iter()
            .flat_map(|(_, u)| &u.extended)
            .filter(|e| e.index == me)
            .flat_map(|e| &e.fields)
            .filter_map(|f| match f {
                players::Field::Animation { id, .. } => Some(format!("anim {id}")),
                players::Field::Hit { damage, .. } => Some(format!("hit {damage}")),
                _ => None,
            })
            .collect()
    };
    let has = |seen: &[String], id: i32| seen.iter().any(|s| *s == format!("anim {id}"));
    let started = Instant::now();
    let end = Instant::now() + Duration::from_secs(90);
    let hit = |seen: &[String]| seen.iter().any(|s| s.starts_with("hit "));
    while !(has(&blocks(&one, 0), 378) && hit(&blocks(&one, 0))) {
        assert!(
            Instant::now() < end,
            "blockone: no block with the dagger (378); own masks {:?}",
            blocks(&one, 0)
        );
        one.send(frame(93, &[])).await;
        one.pump(Duration::from_secs(2)).await;
    }
    let seen = blocks(&one, 0);
    assert!(!has(&seen, 404), "no default block animation: {seen:?}");
    eprintln!(
        "blockone: hit by an aggressive NPC after {:.1} s, blocking with the dagger's 378: {seen:?}",
        started.elapsed().as_secs_f64()
    );
    // Wield the shield: EquipHandler, the listener's update for slot 5.
    one.send(item_option2(1171, 0)).await;
    one.until(Duration::from_secs(10), "the shield in slot 5", |c| {
        c.containers.get(&94).and_then(|e| e.get(&5)) == Some(&(1171, 1))
    })
    .await;
    let from = one.updates.len();
    let end = Instant::now() + Duration::from_secs(90);
    while !(has(&blocks(&one, from), 1156) && hit(&blocks(&one, from))) {
        assert!(
            Instant::now() < end,
            "blockone: no block with the shield (1156); own masks {:?}",
            blocks(&one, from)
        );
        one.send(frame(93, &[])).await;
        one.pump(Duration::from_secs(2)).await;
    }
    let seen = blocks(&one, from);
    assert!(
        !has(&seen, 378) && !has(&seen, 404),
        "only the shield's block after wielding it: {seen:?}"
    );
    eprintln!("blockone: wields the wooden shield (1171) and blocks with 1156: {seen:?}");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// A probe for the test-world kit's one unexplained stall (docs/test-world.md):
/// `kitgoblin`'s setup (attack, strength and defence 20, a bronze sword,
/// Lumbridge's goblins east of the castle) fights `RS09_LIVE_FIGHTS` goblins
/// (default 20) in a row. A fight that sees no hit mark on either side for
/// 30 seconds while the goblin is still shown fails with both positions and
/// the hit history. Opt-in only (`RS09_LIVE_SCENARIOS=goblins`).
async fn goblins_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let at = [3250, 3235, 0];
    write_save_with(&players, "traceone", "goblinkit", at, &[], |save| {
        save["core_data"]["equipment"] =
            serde_json::json!([{"slot": "3", "id": "1277", "amount": "1", "charge": "1000"}]);
        for skill in [0, 1, 2] {
            save["skills"][skill]["static"] = Value::String("20".into());
            save["skills"][skill]["dynamic"] = Value::String("20".into());
            save["skills"][skill]["experience"] = Value::String("4470.0".into());
        }
        // Hitpoints 60: the probe is about the fight stopping, not dying.
        save["skills"][3]["static"] = Value::String("60".into());
        save["skills"][3]["dynamic"] = Value::String("60".into());
        save["skills"][3]["experience"] = Value::String("273742.0".into());
    });
    let fights: usize = std::env::var("RS09_LIVE_FIGHTS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(20);
    let (code, one) = Client::login(address, "goblinkit").await;
    assert_eq!(code, 2, "goblinkit's login");
    let mut one = one.unwrap();
    let goblins = [1769, 1770, 1771, 1772, 1773, 1774, 1775, 1776];
    one.until(Duration::from_secs(10), "goblinkit's goblins", |c| {
        c.base.is_some() && c.npcs.actors.values().any(|n| goblins.contains(&n.type_id))
    })
    .await;
    let me = players::SELF;
    let self_hits = |c: &Client| -> usize {
        c.updates
            .iter()
            .flat_map(|(_, u)| &u.extended)
            .filter(|e| e.index == me)
            .flat_map(|e| &e.fields)
            .filter(|f| matches!(f, players::Field::Hit { .. }))
            .count()
    };
    for fight in 0..fights {
        // Wait for a goblin in view (they respawn).
        one.until_pinging(Duration::from_secs(60), "a goblin in view", |c| {
            c.npcs.actors.values().any(|n| goblins.contains(&n.type_id))
        })
        .await;
        let started = Instant::now();
        let index = attack_nearest(&mut one, &goblins, "goblin").await;
        let mut seen = (one.npc_hits.len(), self_hits(&one));
        let mut last_hit = Instant::now();
        let mut ping = Instant::now();
        while one.npcs.actors.contains_key(&index) {
            let now = (one.npc_hits.len(), self_hits(&one));
            if now != seen {
                seen = now;
                last_hit = Instant::now();
            }
            if last_hit.elapsed() > Duration::from_secs(30) {
                // Ten seconds of both positions, one sample a second.
                let mut trail = Vec::new();
                for _ in 0..10 {
                    let base = one.base.unwrap();
                    let goblin = one
                        .npcs
                        .actors
                        .get(&index)
                        .map(|n| [base[0] + n.tile[0], base[1] + n.tile[1]]);
                    let me = one.position();
                    trail.push(([me[0], me[1]], goblin));
                    one.send(frame(93, &[])).await;
                    one.pump(Duration::from_secs(1)).await;
                }
                eprintln!("goblinkit: after the stall, (player, goblin) each second: {trail:?}");
                let base = one.base.unwrap();
                let goblin = one.npcs.actors.get(&index).map(|n| {
                    (
                        n.type_id,
                        [base[0] + n.tile[0], base[1] + n.tile[1], base[2]],
                    )
                });
                let hits: Vec<_> = one
                    .npc_hits
                    .iter()
                    .filter(|(i, _, _)| *i == index)
                    .collect();
                panic!(
                    "goblinkit: fight {fight} stalled: no hit for 30 s; player at {:?}, goblin {index} {goblin:?},                      its hit marks {hits:?}, hitpoints {:?}, last messages {:?}",
                    one.position(),
                    one.skills.get(&3),
                    &one.messages[one.messages.len().saturating_sub(5)..]
                );
            }
            assert!(
                !one.closed,
                "goblinkit: the connection closed in fight {fight}"
            );
            if ping.elapsed() > Duration::from_secs(5) {
                one.send(frame(93, &[])).await;
                ping = Instant::now();
            }
            one.pump(Duration::from_millis(200)).await;
        }
        eprintln!(
            "goblinkit: fight {fight}: goblin {index} gone after {:.1} s",
            started.elapsed().as_secs_f64()
        );
    }
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The stall the goblin probe found: an attacker and its victim on one tile.
/// `tileone` (attack and strength 1, so fights last) fights goblins and,
/// after each hit mark, `::tele`s onto the goblin's tile; up to 25 tries.
/// The scenario fails if the two stand on one tile with no hit mark on
/// either side for 30 seconds (the original's swing refuses on a shared tile
/// and the combat pulse's MovementPulse steps out from a border tile).
async fn same_tile_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let at = [3250, 3235, 0];
    write_save_with(&players, "traceone", "tileone", at, &[], |save| {
        save["core_data"]["equipment"] =
            serde_json::json!([{"slot": "3", "id": "1277", "amount": "1", "charge": "1000"}]);
        save["skills"][1]["static"] = Value::String("20".into());
        save["skills"][1]["dynamic"] = Value::String("20".into());
        save["skills"][1]["experience"] = Value::String("4470.0".into());
        save["skills"][3]["static"] = Value::String("60".into());
        save["skills"][3]["dynamic"] = Value::String("60".into());
        save["skills"][3]["experience"] = Value::String("273742.0".into());
    });
    let (code, one) = Client::login(address, "tileone").await;
    assert_eq!(code, 2, "tileone's login");
    let mut one = one.unwrap();
    let goblins = [1769, 1770, 1771, 1772, 1773, 1774, 1775, 1776];
    let me = players::SELF;
    let all_hits = |c: &Client| -> usize {
        c.npc_hits.len()
            + c.updates
                .iter()
                .flat_map(|(_, u)| &u.extended)
                .filter(|e| e.index == me)
                .flat_map(|e| &e.fields)
                .filter(|f| matches!(f, players::Field::Hit { .. }))
                .count()
    };
    let goblin_at = |c: &Client, index: usize| {
        let base = c.base.unwrap();
        c.npcs
            .actors
            .get(&index)
            .map(|n| [base[0] + n.tile[0], base[1] + n.tile[1], base[2]])
    };
    let mut shared = 0;
    let mut index = None;
    for attempt in 0..25 {
        if index.is_none_or(|i| !one.npcs.actors.contains_key(&i)) {
            one.until_pinging(Duration::from_secs(60), "a goblin in view", |c| {
                c.npcs.actors.values().any(|n| goblins.contains(&n.type_id))
            })
            .await;
            index = Some(attack_nearest(&mut one, &goblins, "goblin").await);
        }
        let i = index.unwrap();
        let Some(tile) = goblin_at(&one, i) else {
            continue;
        };
        one.send(command(&format!(
            "tele {} {} {}",
            tile[0], tile[1], tile[2]
        )))
        .await;
        one.pump(Duration::from_millis(1200)).await;
        let mut trail = Vec::new();
        let mut hits = all_hits(&one);
        let mut quiet = Instant::now();
        let end = Instant::now() + Duration::from_secs(40);
        while Instant::now() < end && one.npcs.actors.contains_key(&i) {
            let p = one.position();
            let g = goblin_at(&one, i);
            if g != Some(p) {
                quiet = Instant::now();
            }
            if all_hits(&one) != hits {
                hits = all_hits(&one);
                quiet = Instant::now();
            }
            trail.push(([p[0], p[1]], g.map(|g| [g[0], g[1]])));
            assert!(
                quiet.elapsed() < Duration::from_secs(30),
                "tileone: try {attempt}: on goblin {i}'s tile with no hit for 30 s; (player, goblin) each second: {trail:?}"
            );
            if g != Some(p) && trail.len() > 3 {
                break;
            }
            one.send(frame(93, &[])).await;
            one.pump(Duration::from_secs(1)).await;
        }
        if trail.first().is_some_and(|(p, g)| Some(*p) == *g) {
            shared += 1;
        }
        eprintln!("tileone: try {attempt}: (player, goblin) each second: {trail:?}");
    }
    eprintln!("tileone: shared the goblin's tile in {shared} of 25 tries without a stall");
    assert!(shared > 0, "tileone never shared a goblin's tile");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// Hit marks on either side seen by a client: on NPCs and in its own mask
/// blocks.
fn hit_count(c: &Client) -> usize {
    c.npc_hits.len()
        + c.updates
            .iter()
            .flat_map(|(_, u)| &u.extended)
            .filter(|e| e.index == players::SELF)
            .flat_map(|e| &e.fields)
            .filter(|f| matches!(f, players::Field::Hit { .. }))
            .count()
}
/// An NPC's absolute tile as the client shows it.
fn npc_tile(c: &Client, index: usize) -> Option<[i32; 3]> {
    let base = c.base?;
    c.npcs
        .actors
        .get(&index)
        .map(|n| [base[0] + n.tile[0], base[1] + n.tile[1], base[2]])
}
fn chebyshev(a: [i32; 3], b: [i32; 3]) -> i32 {
    (a[0] - b[0]).abs().max((a[1] - b[1]).abs())
}
/// The (player, NPC) tiles, one entry per server tick.
type Trail = Vec<([i32; 2], Option<[i32; 2]>)>;
/// Waits, one player update (one server tick) at a time, until the target
/// (with `only_target`) or either side takes a hit mark or `bound` ticks pass; answers the ticks taken and the
/// trail.
async fn ticks_to_hit(
    one: &mut Client,
    index: usize,
    bound: usize,
    only_target: bool,
) -> (Option<usize>, Trail) {
    let count = |c: &Client| {
        if only_target {
            c.npc_hits.iter().filter(|(i, _, _)| *i == index).count()
        } else {
            hit_count(c)
        }
    };
    let hits = count(one);
    let from = one.updates.len();
    let mut trail = Vec::new();
    let end = Instant::now() + Duration::from_secs(120);
    let mut seen = from;
    let mut ping = Instant::now();
    while Instant::now() < end {
        if one.updates.len() > seen {
            seen = one.updates.len();
            let p = one.position();
            trail.push(([p[0], p[1]], npc_tile(one, index).map(|t| [t[0], t[1]])));
        }
        let ticks = one.updates.len() - from;
        if count(one) > hits {
            return (Some(ticks), trail);
        }
        if ticks > bound {
            return (None, trail);
        }
        if ping.elapsed() > Duration::from_secs(5) {
            one.send(frame(93, &[])).await;
            ping = Instant::now();
        }
        one.pump(Duration::from_millis(100)).await;
    }
    (None, trail)
}

/// Attacking an NPC while it walks (the circling report): `moveone` (the
/// goblin probe's character) waits until a goblin within 8 tiles is seen
/// stepping, attacks it at once and must see a hit mark on that goblin
/// within `d + 10 + 4` ticks, `d` the
/// Chebyshev distance at the click: the player and the goblin both walk a
/// tile a tick, so the gap closes once the goblin's walk ends, and one
/// wander walk is at most 10 tiles (a target within `radius / 2` = 5 of its
/// spawn on each axis, the default radius 11); 4 ticks are the packet's
/// tick, the swing as soon as the combat pulse finds the goblin in reach,
/// melee's impact a tick later and a tick of slack. Each goblin is killed
/// before the next of five attacks, so no earlier fight is still running.
async fn moving_target_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let at = [3250, 3235, 0];
    write_save_with(&players, "traceone", "moveone", at, &[], |save| {
        save["core_data"]["equipment"] =
            serde_json::json!([{"slot": "3", "id": "1277", "amount": "1", "charge": "1000"}]);
        for skill in [0, 1, 2] {
            save["skills"][skill]["static"] = Value::String("20".into());
            save["skills"][skill]["dynamic"] = Value::String("20".into());
            save["skills"][skill]["experience"] = Value::String("4470.0".into());
        }
        save["skills"][3]["static"] = Value::String("60".into());
        save["skills"][3]["dynamic"] = Value::String("60".into());
        save["skills"][3]["experience"] = Value::String("273742.0".into());
    });
    let (code, one) = Client::login(address, "moveone").await;
    assert_eq!(code, 2, "moveone's login");
    let mut one = one.unwrap();
    let goblins = [1769, 1770, 1771, 1772, 1773, 1774, 1775, 1776];
    one.until(Duration::from_secs(10), "moveone's goblins", |c| {
        c.base.is_some() && c.npcs.actors.values().any(|n| goblins.contains(&n.type_id))
    })
    .await;
    for attempt in 0..5 {
        // A goblin that stepped since the last look.
        let mut last: std::collections::BTreeMap<usize, [i32; 3]> = Default::default();
        let end = Instant::now() + Duration::from_secs(120);
        let (index, d) = loop {
            assert!(Instant::now() < end, "moveone: no goblin seen walking");
            let here = one.position();
            let mut moving = None;
            let seen: Vec<usize> = one
                .npcs
                .actors
                .iter()
                .filter(|(_, n)| goblins.contains(&n.type_id))
                .map(|(i, _)| *i)
                .collect();
            for i in seen {
                let t = npc_tile(&one, i).unwrap();
                if last.get(&i).is_some_and(|l| *l != t) && chebyshev(t, here) <= 8 {
                    moving = Some((i, chebyshev(t, here)));
                }
                last.insert(i, t);
            }
            if let Some(m) = moving {
                break m;
            }
            one.send(frame(93, &[])).await;
            one.pump(Duration::from_millis(600)).await;
        };
        one.send(frame(3, &[&la16(index as i32)])).await;
        let bound = d as usize + 10 + 4;
        let (ticks, trail) = ticks_to_hit(&mut one, index, bound, true).await;
        let Some(ticks) = ticks else {
            panic!(
                "moveone: attempt {attempt}: no hit within {bound} ticks of attacking walking goblin {index} {d} tiles away; (player, goblin) each tick: {trail:?}"
            );
        };
        eprintln!(
            "moveone: attempt {attempt}: walking goblin {index} {d} tiles away, first hit after {ticks} ticks (bound {bound}): {trail:?}"
        );
        // The goblin dies before the next attempt.
        one.until_pinging(Duration::from_secs(90), "the goblin's death", |c| {
            !c.npcs.actors.contains_key(&index)
        })
        .await;
    }
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The mutual chase (the circling report): `chaseone` (the aggression
/// scenario's save with `allow_admin_aggression`) is attacked by a giant rat
/// (86, aggressive, attack speed 4), walks four tiles away, then attacks the
/// nearest giant rat back, so each chases the other. A hit mark on either
/// side must follow within `d + 4 + 4` ticks of the click, `d` the Chebyshev
/// distance then: the rat walks a tile a tick and is in reach within `d`
/// ticks while the original's wait rule holds the player still, its next
/// attack is at most its speed (4) ticks away, and 4 ticks are the packet's
/// tick, the swing, melee's impact a tick later and a tick of slack. Three
/// rounds.
async fn mutual_chase_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let at = [3196, 3206, 0];
    write_save_with(&players, "traceone", "chaseone", at, &[], |save| {
        let list = save
            .as_object_mut()
            .unwrap()
            .entry("attributes")
            .or_insert_with(|| Value::Array(vec![]));
        list.as_array_mut().unwrap().push(
            serde_json::json!({"key": "allow_admin_aggression", "type": "bool", "value": true}),
        );
    });
    let (code, one) = Client::login(address, "chaseone").await;
    assert_eq!(code, 2, "chaseone's login");
    let mut one = one.unwrap();
    one.until(Duration::from_secs(10), "chaseone's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let self_hits = |c: &Client| -> usize {
        c.updates
            .iter()
            .flat_map(|(_, u)| &u.extended)
            .filter(|e| e.index == players::SELF)
            .flat_map(|e| &e.fields)
            .filter(|f| matches!(f, players::Field::Hit { .. }))
            .count()
    };
    for round in 0..3 {
        // A rat attacks.
        let before = self_hits(&one);
        one.until_pinging(Duration::from_secs(90), "a rat hitting chaseone", |c| {
            self_hits(c) > before
        })
        .await;
        // Walk four tiles away (west, then east the next round).
        let p = one.position();
        let dx = if round % 2 == 0 { -4 } else { 4 };
        one.send(actions::worldspace_walk(p[0] + dx, p[1], false))
            .await;
        one.pump(Duration::from_millis(2400)).await;
        // Attack the nearest giant rat back.
        let here = one.position();
        let (index, d) = one
            .npcs
            .actors
            .iter()
            .filter(|(_, n)| n.type_id == 86)
            .map(|(i, _)| (*i, chebyshev(npc_tile(&one, *i).unwrap(), here)))
            .min_by_key(|(_, d)| *d)
            .expect("a giant rat in view");
        one.send(frame(3, &[&la16(index as i32)])).await;
        let bound = d as usize + 4 + 4;
        let (ticks, trail) = ticks_to_hit(&mut one, index, bound, false).await;
        let Some(ticks) = ticks else {
            panic!(
                "chaseone: round {round}: no hit within {bound} ticks of attacking rat {index} {d} tiles away after walking off; (player, rat) each tick: {trail:?}"
            );
        };
        eprintln!(
            "chaseone: round {round}: rat {index} {d} tiles away, first hit after {ticks} ticks (bound {bound}): {trail:?}"
        );
    }
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// A scenery option: a saved character next to the ladder (36768) east of
/// Lumbridge castle at 3229,3213 uses Climb-up (opcode 254):
/// processSceneryAction, the legacy walk and arrival, the global handlers'
/// LadderManagingPlugin and ClimbActionHandler (lock, animation 828, the
/// one-tick pulse and the teleport location): the client's position reaches
/// the floor above.
async fn scenery_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let at = [3229, 3212, 0];
    write_save(&players, "traceone", "climbone", at, &[]);
    let (code, one) = Client::login(address, "climbone").await;
    assert_eq!(code, 2, "climbone's login");
    let mut one = one.unwrap();
    one.until(Duration::from_secs(10), "climbone's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    assert_eq!(one.position(), at, "climbone's saved location");
    let from = one.updates.len();
    one.send(scenery_option1(36768, 3229, 3213)).await;
    one.until(Duration::from_secs(10), "the floor above the ladder", |c| {
        c.players.plane == 1
    })
    .await;
    let climbed = one.updates[from..].iter().any(|(_, u)| {
        u.extended.iter().any(|e| {
            e.index == one.index as usize
                && e.fields
                    .iter()
                    .any(|f| matches!(f, players::Field::Animation { id: 828, .. }))
        })
    });
    eprintln!(
        "climbone climbed the ladder 36768 at [3229, 3213, 0]: now on plane {} at {:?} (climb animation 828 seen: {climbed})",
        one.players.plane,
        one.players.self_player().tile()
    );
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The multiway overlay of `MultiwayCombatZone` (world/zone_impls.rs) in
/// Al Kharid's palace (region 13105, borders 3282..3303 x 3159..3177),
/// where the live world used to refuse "the window pane id from a zone" and
/// so the walk. `enter` sends Interface(getWindowPaneId(), 7 fixed or 17
/// resizable, 745, walkable) and then the config (745, 1, shown); `leave`
/// sends CloseInterface with the same pane and child. Run once resizable
/// and once fixed.
async fn multiway_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    multiway_part(address, saves, "multione", 2).await;
    multiway_part(address, saves, "multitwo", 1).await;
}

/// The counter `c` for which `build(c)` writes exactly `frame`'s payload.
fn counter_of(frame: &Frame, build: impl Fn(i32) -> Frame) -> Option<i32> {
    (0..=0xFFFF).find(|&c| {
        let expected = build(c);
        expected.opcode == frame.opcode && expected.payload == frame.payload
    })
}

/// One character of [`multiway_scenario`]. It logs in inside the palace
/// without the tutorial, so `LoginConfiguration.configureGameWorld` runs at
/// login: `sendGameConfiguration` opens the WindowsPane (746 resizable, 548
/// fixed) before `RegionManager.move` reaches the zone's enter, so the
/// overlay's pane is that WindowsPane. It uses bread on an Al-Kharid warrior
/// (18; no handler: "Nothing interesting happens." on arrival), walks out of
/// the palace (the leave) and talks to Zeke (541): that walk reaches him.
async fn multiway_part(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
    name: &str,
    window_mode: u8,
) {
    let players = saves.join("players");
    let start = [3293, 3168, 0];
    write_save(&players, "traceone", name, start, &[(0, 2309, 1)]);
    let (code, one) = Client::login_with(address, name, false, window_mode).await;
    assert_eq!(code, 2, "{name}'s login");
    let mut one = one.unwrap();
    one.until(Duration::from_secs(10), "the rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    assert_eq!(one.position(), start, "{name}'s saved location");
    let (pane, child) = if one.resizable { (746, 17) } else { (548, 7) };
    let pointer = (pane << 16) | child;
    let overlay = |f: &Frame| {
        f.opcode == 155
            && f.payload.len() == 9
            && u16::from_be_bytes([f.payload[7], f.payload[8]]) == 745
    };
    one.until(
        Duration::from_secs(10),
        "the multiway overlay at login",
        |c| c.frames.iter().any(overlay),
    )
    .await;
    one.pump(Duration::from_secs(1)).await;
    let opens: Vec<usize> = (0..one.frames.len())
        .filter(|&i| overlay(&one.frames[i]))
        .collect();
    assert_eq!(opens.len(), 1, "{name}: one overlay open at login");
    let open_at = opens[0];
    let open_count = counter_of(&one.frames[open_at], |c| {
        updates::open_interface(1, pointer, c, 745)
    })
    .unwrap_or_else(|| {
        panic!(
            "{name}: the overlay open is not Interface({pane}, {child}, 745, walkable): {}",
            hex(&one.frames[open_at].payload)
        )
    });
    // The WindowsPane of sendGameConfiguration comes first.
    let windows = updates::windows_pane(pane, 0, 0);
    let pane_at = one
        .frames
        .iter()
        .position(|f| {
            f.opcode == windows.opcode
                && f.payload.len() == windows.payload.len()
                && f.payload[..2] == windows.payload[..2]
        })
        .unwrap_or_else(|| panic!("{name}: no WindowsPane {pane}"));
    assert!(
        pane_at < open_at,
        "{name}: WindowsPane {pane} before the overlay"
    );
    // sendInterfaceConfig(745, 1, false) after it, with the next count.
    let config = updates::interface_hidden(false, (open_count + 1) & 0xFFFF, (745 << 16) | 1);
    let config_at = one.frames[open_at + 1..]
        .iter()
        .position(|f| f.opcode == config.opcode && f.payload == config.payload)
        .map(|i| i + open_at + 1);
    assert!(
        config_at.is_some(),
        "{name}: the overlay's config (745, 1, shown) with count {} after the open",
        open_count + 1
    );
    eprintln!(
        "{name} (window mode {window_mode}): WindowsPane {pane} at frame {pane_at}; Interface({pane}, {child}, 745) count {open_count} at frame {open_at}; config at {config_at:?}"
    );

    // Bread on the nearest Al-Kharid warrior: the walk runs inside the zone.
    let warrior = |c: &Client| nearest_npcs(c, &[18]).first().map(|(i, _)| *i as i32);
    one.until(Duration::from_secs(15), "an Al-Kharid warrior", |c| {
        warrior(c).is_some()
    })
    .await;
    let index = warrior(&one).unwrap();
    let from = one.messages.len();
    one.send(use_with_npc(2309, 0, index)).await;
    one.until(
        Duration::from_secs(20),
        "nothing interesting (warrior)",
        |c| {
            c.messages[from..]
                .iter()
                .any(|(_, m)| m == "Nothing interesting happens.")
        },
    )
    .await;
    let at = one.position();
    eprintln!("{name} used bread on an Al-Kharid warrior (index {index}): {start:?} -> {at:?}");

    // Walk out of the palace toward Zeke (out of view from the hall): the
    // walk leaves the zone, CloseInterface 149 with the same pointer.
    let frames_from = one.frames.len();
    one.send(actions::worldspace_walk(3290, 3183, false)).await;
    one.until(Duration::from_secs(30), "the walk out of the palace", |c| {
        c.position()[1] > 3177
    })
    .await;
    // Talk to Zeke: the walk reaches him.
    let zeke = |c: &Client| {
        nearest_npcs(c, &[541])
            .first()
            .map(|(i, p)| (*i as i32, *p))
    };
    one.until(Duration::from_secs(15), "Zeke", |c| zeke(c).is_some())
        .await;
    // Zeke wanders: a walk that ends a tile beyond him clicks him again
    // where he now stands (npc_action_until).
    npc_action_until(
        &mut one,
        "the walk to Zeke",
        |c| zeke(c).map(|(i, _)| i),
        npc_option1,
        |c| {
            let Some((_, z)) = zeke(c) else { return false };
            let p = c.position();
            (p[0] - z[0]).abs().max((p[1] - z[1]).abs()) <= 1
        },
    )
    .await;
    one.pump(Duration::from_secs(2)).await;
    let closes: Vec<i32> = one.frames[frames_from..]
        .iter()
        .filter(|f| f.opcode == 149)
        .filter_map(|f| counter_of(f, |c| updates::close_interface(c, pointer)))
        .collect();
    let at = one.position();
    eprintln!(
        "{name} walked out of the palace and talked to Zeke: at {at:?}; CloseInterface({pane}, {child}) counts {closes:?}"
    );
    assert!(at[1] > 3177, "{name} left the multiway box");
    assert_eq!(
        closes.len(),
        1,
        "{name}: one CloseInterface({pane}, {child}) of the overlay"
    );
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The server frames' client-script ids from frame `from` on, with each
/// frame's number.
fn scripts_from(c: &Client, from: usize) -> Vec<(usize, i32)> {
    c.frames
        .iter()
        .enumerate()
        .skip(from)
        .filter_map(|(n, f)| match updates::ServerUpdate::decode(f) {
            Ok(Some(updates::ServerUpdate::RunClientScript { id, .. })) => Some((n, id)),
            _ => None,
        })
        .collect()
}
/// The interface closes (149) from frame `from` on: (frame number, pane
/// child).
fn closes_from(c: &Client, from: usize) -> Vec<(usize, i32)> {
    c.frames
        .iter()
        .enumerate()
        .skip(from)
        .filter(|(_, f)| f.opcode == 149 && f.payload.len() == 6)
        .map(|(n, f)| {
            (
                n,
                i32::from(u16::from_be_bytes([f.payload[4], f.payload[5]])),
            )
        })
        .collect()
}
/// A main interface's pane child (fixed 11, resizable 6) and a single tab's
/// (fixed 80, resizable 76).
const MAIN_CHILD: [i32; 2] = [11, 6];
const SINGLE_TAB_CHILD: [i32; 2] = [80, 76];

/// The tab buttons that open interfaces through the global handlers'
/// ContentAPI services (`openInterface`, `openSingleTab`), with their open
/// and close listeners run where the interface manager calls them
/// (world/live/global_ui.rs). Worn items' "Show equipment stats" (387:55)
/// opens 667: its onOpen sends the access mask, EquipmentContainer.update's
/// bonus texts and opens the single tab 670, whose onOpen generates the
/// inventory items (script 150, key 93), all before 667's own interface
/// packet. Close (184) runs 667's onClose, which closes the single tab
/// (149 to child 80), then 667 itself closes (149 to child 11). "Items kept
/// on death" (387:52) runs its onOpen's script 118 before 102's interface
/// packet. The settings tab's graphics and audio buttons (261:16, 261:18)
/// open 742 and 743; the stats tab's Attack (320:125) opens the skill guide
/// 499 and sets varp 965 to its config 1.
async fn interfaces_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let at = [3222, 3218, 0];
    write_save(&players, "traceone", "ifaceone", at, &[(0, 1205, 1)]);
    let (code, one) = Client::login(address, "ifaceone").await;
    assert_eq!(code, 2, "ifaceone's login");
    let mut one = one.unwrap();
    one.until(Duration::from_secs(10), "ifaceone's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    one.pump(Duration::from_secs(1)).await;

    // Show equipment stats: 670 (from 667's onOpen), then 667.
    let opened = one.opened.len();
    let frames = one.frames.len();
    let texts = one.texts.len();
    one.send(button(387, 55)).await;
    one.until(Duration::from_secs(10), "the equipment stats screen", |c| {
        c.opened[opened..].iter().any(|(_, id)| *id == 667)
    })
    .await;
    let order: Vec<(usize, i32)> = one.opened[opened..]
        .iter()
        .copied()
        .filter(|(_, id)| [667, 670].contains(id))
        .collect();
    assert_eq!(
        order.iter().map(|(_, id)| *id).collect::<Vec<_>>(),
        [670, 667],
        "667's onOpen opens 670 before 667 itself"
    );
    let main_667 = order[1].0;
    let script_150 = scripts_from(&one, frames)
        .into_iter()
        .find(|(_, id)| *id == 150)
        .expect("the inventory side's items (InterfaceContainer script 150)");
    assert!(
        script_150.0 < main_667,
        "670's onOpen (script 150) comes before 667's interface packet"
    );
    assert!(
        one.texts[texts..]
            .iter()
            .any(|(n, p, t)| *p == (667 << 16 | 34) && t == "Attack bonus" && *n < main_667),
        "EquipmentContainer.update's texts on 667, before its interface packet"
    );
    assert!(
        one.texts[texts..]
            .iter()
            .any(|(_, p, t)| *p == (667 << 16 | 36) && t.starts_with("Stab: ")),
        "the bonus texts on 667"
    );
    // Close: 667's onClose closes the single tab 670, then 667 closes.
    let frames = one.frames.len();
    one.send(close_interface()).await;
    one.until(
        Duration::from_secs(10),
        "667 and its single tab closed",
        |c| {
            let closes = closes_from(c, frames);
            closes.iter().any(|(_, ch)| SINGLE_TAB_CHILD.contains(ch))
                && closes.iter().any(|(_, ch)| MAIN_CHILD.contains(ch))
        },
    )
    .await;
    let closes = closes_from(&one, frames);
    let tab = closes
        .iter()
        .position(|(_, ch)| SINGLE_TAB_CHILD.contains(ch))
        .unwrap();
    let main = closes
        .iter()
        .position(|(_, ch)| MAIN_CHILD.contains(ch))
        .unwrap();
    assert!(
        tab < main,
        "667's onClose closes the single tab before 667 itself"
    );
    eprintln!("ifaceone: equipment stats opened 670 then 667; Close closed 670, then 667");

    // Items kept on death: script 118 from 102's onOpen, then 102.
    let opened = one.opened.len();
    let frames = one.frames.len();
    one.send(button(387, 52)).await;
    one.until(Duration::from_secs(10), "items kept on death", |c| {
        c.opened[opened..].iter().any(|(_, id)| *id == 102)
    })
    .await;
    let opened_102 = one.opened[opened..]
        .iter()
        .find(|(_, id)| *id == 102)
        .unwrap()
        .0;
    let script_118 = scripts_from(&one, frames)
        .into_iter()
        .find(|(_, id)| *id == 118)
        .expect("102's onOpen runs script 118");
    assert!(
        script_118.0 < opened_102,
        "102's onOpen (script 118) comes before 102's interface packet"
    );
    one.send(close_interface()).await;
    one.pump(Duration::from_millis(600)).await;
    eprintln!("ifaceone: items kept on death ran script 118, then opened 102");

    // The settings tab's graphics (742) and audio (743) settings: each
    // opens as the main interface and Close closes it.
    for (child, id) in [(16, 742), (18, 743)] {
        let opened = one.opened.len();
        one.send(button(261, child)).await;
        one.until(Duration::from_secs(10), "a settings interface", |c| {
            c.opened[opened..].iter().any(|(_, i)| *i == id)
        })
        .await;
        let frames = one.frames.len();
        one.send(close_interface()).await;
        one.until(
            Duration::from_secs(10),
            "the settings interface closed",
            |c| {
                closes_from(c, frames)
                    .iter()
                    .any(|(_, ch)| MAIN_CHILD.contains(ch))
            },
        )
        .await;
    }
    eprintln!("ifaceone: the settings tab opened and closed 742 and 743");

    // The stats tab's Attack: the skill guide 499 and varp 965 = 1.
    let opened = one.opened.len();
    let frames = one.frames.len();
    one.send(button(320, 125)).await;
    one.until(Duration::from_secs(10), "the skill guide", |c| {
        c.opened[opened..].iter().any(|(_, i)| *i == 499)
    })
    .await;
    one.pump(Duration::from_millis(600)).await;
    let varp = one.frames[frames..].iter().any(|f| {
        matches!(
            updates::ServerUpdate::decode(f),
            Ok(Some(updates::ServerUpdate::Varp { id: 965, value: 1 }))
        )
    });
    assert!(varp, "the skill guide's varp 965 = 1");
    one.send(close_interface()).await;
    one.pump(Duration::from_millis(600)).await;
    eprintln!("ifaceone: the stats tab opened the skill guide 499 (varp 965 = 1)");

    // The graphics options' display modes: DISPLAY_UPDATE (243) runs
    // InterfaceManager.switchWindowMode. The test client logged in with
    // window mode 2; mode 1 (the fixed pane 548) and back to 2 (746) each
    // send the tabs again, then the chat options 751 and the chat frame
    // 752, in that order. `ifaceone` has not completed the
    // tutorial: the live world opens the default tabs for it (the options
    // tab 261 among them), as its login does.
    for mode in [1u8, 2] {
        let opened = one.opened.len();
        one.send(frame(243, &[&[mode], &be16(1024), &be16(768), &[0]]))
            .await;
        one.until(
            Duration::from_secs(10),
            "the window mode's interfaces",
            |c| c.opened[opened..].iter().any(|(_, id)| *id == 752),
        )
        .await;
        let ids: Vec<i32> = one.opened[opened..].iter().map(|(_, id)| *id).collect();
        let at = |id: i32| ids.iter().position(|i| *i == id);
        let options = at(261).unwrap_or_else(|| panic!("mode {mode}: the options tab, {ids:?}"));
        let chat_options =
            at(751).unwrap_or_else(|| panic!("mode {mode}: the chat options, {ids:?}"));
        let chat = at(752).unwrap();
        assert!(
            options < chat_options && chat_options < chat,
            "mode {mode}: tabs, then 751, then 752: {ids:?}"
        );
    }
    // The same mode again changes nothing.
    let opened = one.opened.len();
    one.send(frame(243, &[&[2u8], &be16(1024), &be16(768), &[0]]))
        .await;
    one.pump(Duration::from_millis(1200)).await;
    assert!(
        one.opened[opened..].is_empty(),
        "the window mode the client already has opens nothing"
    );
    eprintln!("ifaceone: display modes 1 and 2 reopened the tabs, 751 and 752");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The combat close path: `CombatPulse.setCombatFlags` closes the
/// attacking player's interfaces (`entity.interfaceManager.close()`) and a
/// victim player's (world/live/combat/host.rs) with the world's interface
/// context, so the equipment screen's onClose runs there too. `ifacefight`
/// (full hitpoints, next to the Lumbridge swamp's giant rats) attacks the
/// nearest giant rat itself (no random aggressor), then opens the equipment
/// stats (667 with its single tab 670); the next swing of the fight, its
/// own or the rat's, closes 670 (149 to child 80) and then 667.
async fn interfaces_combat_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    const GIANT_RATS: [i32; 4] = [86, 87, 446, 950];
    let players = saves.join("players");
    let at = [3196, 3206, 0];
    write_save_with(&players, "traceone", "ifacefight", at, &[], |save| {
        let list = save
            .as_object_mut()
            .unwrap()
            .entry("attributes")
            .or_insert_with(|| Value::Array(vec![]));
        list.as_array_mut()
            .unwrap()
            .push(serde_json::json!({"key": "tutorial:complete", "type": "bool", "value": true}));
    });
    let (code, one) = Client::login(address, "ifacefight").await;
    assert_eq!(code, 2, "ifacefight's login");
    let mut one = one.unwrap();
    one.until(Duration::from_secs(10), "ifacefight's lobby", |c| {
        c.base.is_some() && c.frames.iter().any(|f| f.opcode == 164)
    })
    .await;
    one.send(button(378, 140)).await;
    one.until(
        Duration::from_secs(10),
        "ifacefight in the game world with giant rats in view",
        |c| {
            !c.updates.is_empty()
                && c.npcs
                    .actors
                    .values()
                    .any(|n| GIANT_RATS.contains(&n.type_id))
        },
    )
    .await;
    // Attack a giant rat, then open the equipment screen while the fight
    // goes on; a rat that dies before a swing lands while 667 is open is
    // replaced by the next nearest (at most three fights).
    let started = Instant::now();
    let mut fights = 0;
    'fight: loop {
        fights += 1;
        assert!(
            fights <= 3,
            "ifacefight: three fights and no swing closed the equipment screen"
        );
        let rat = attack_nearest(&mut one, &GIANT_RATS, "giant rat").await;
        let opened = one.opened.len();
        // From before the button: a swing in the tick that opens 667 can
        // close it in the same batch of frames.
        let frames = one.frames.len();
        one.send(button(387, 55)).await;
        one.until(Duration::from_secs(10), "the equipment stats screen", |c| {
            c.opened[opened..].iter().any(|(_, id)| *id == 667)
        })
        .await;
        let end = Instant::now() + Duration::from_secs(20);
        while Instant::now() < end {
            one.pump(Duration::from_secs(1)).await;
            one.send(Frame {
                opcode: 93,
                payload: vec![],
            })
            .await;
            let closes = closes_from(&one, frames);
            if closes.iter().any(|(_, ch)| MAIN_CHILD.contains(ch)) {
                let tab = closes
                    .iter()
                    .position(|(_, ch)| SINGLE_TAB_CHILD.contains(ch));
                let main = closes
                    .iter()
                    .position(|(_, ch)| MAIN_CHILD.contains(ch))
                    .unwrap();
                assert!(
                    tab.is_some_and(|t| t < main),
                    "the combat close runs 667's onClose (670 closed first): {closes:?}"
                );
                eprintln!(
                    "ifacefight: the fight with giant rat {rat} closed the equipment screen after {:.1} s: 670, then 667",
                    started.elapsed().as_secs_f64()
                );
                break 'fight;
            }
        }
    }
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// A two-way staircase: Lumbridge castle's north staircase on the middle
/// floor (36777, options Climb, Climb-up, Climb-down). Its first option,
/// "Climb", finds a staircase above and below, so ClimbActionHandler sends
/// the options "Climb Up." / "Climb Down." (chatbox 228) and sets
/// ClimbDialogue as the player's dialogue (world/live/global_ui.rs). The
/// chosen option (Continue 132 on 228:2 or 228:3) locks the player, submits
/// the one-tick pulse and ends the dialogue (`end()`: the chatbox back to
/// 137); the pulse climbs: one character reaches the top floor, another the
/// ground floor, each on its staircase's destination tile. Another Continue
/// on 228 then does nothing (the dialogue is cleared). A third character
/// clicks a settings button while the options are up: IfAction closes the
/// dialogue first (PacketProcessor.processIfAction), the chatbox goes back
/// to 137, the button still opens 742, and a late Continue on the options
/// climbs nowhere. A fourth walks away while the options are up:
/// processWalkPacket closes the options chatbox (228 is not walkable) and
/// the dialogue, then walks.
async fn climb_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let at = [3206, 3229, 1];
    let offered = |c: &Client, from: usize| {
        let at = |child: i32, text: &str| {
            c.texts[from..]
                .iter()
                .any(|(_, p, t)| *p == (228 << 16 | child) && t == text)
        };
        at(2, "Climb Up.") && at(3, "Climb Down.")
    };
    for (name, child, destination) in [
        ("stairup", 2, CLIMBED_UP),
        ("stairdown", 3, CLIMBED_DOWN),
        ("stairleave", 0, at),
        ("stairwalk", -1, WALKED_OFF),
    ] {
        write_save(&players, "traceone", name, at, &[]);
        let (code, one) = Client::login(address, name).await;
        assert_eq!(code, 2, "{name}'s login");
        let mut one = one.unwrap();
        one.until(Duration::from_secs(10), "the rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
        assert_eq!(one.players.plane, 1, "{name} starts on the middle floor");
        let from = one.texts.len();
        let opened = one.opened.len();
        one.send(scenery_option1(36777, STAIRS[0], STAIRS[1])).await;
        one.until(Duration::from_secs(10), "the climb options", |c| {
            offered(c, from)
        })
        .await;
        assert!(
            one.texts[from..]
                .iter()
                .any(|(_, p, t)| *p == (228 << 16 | 1) && t == "What would you like to do?"),
            "the options' title"
        );
        assert!(
            one.opened[opened..].iter().any(|(_, id)| *id == 228),
            "the options chatbox 228"
        );
        let opened = one.opened.len();
        let frames = one.frames.len();
        if child == 0 {
            // Interrupted: a settings button closes the dialogue first.
            one.send(button(261, 16)).await;
            one.until(
                Duration::from_secs(10),
                "the dialogue closed, 742 open",
                |c| {
                    chatbox_restored(c, frames).is_some()
                        && c.opened[opened..].iter().any(|(_, id)| *id == 742)
                },
            )
            .await;
            let back = chatbox_restored(&one, frames).unwrap();
            let settings = one.opened[opened..]
                .iter()
                .find(|(_, id)| *id == 742)
                .unwrap()
                .0;
            assert!(
                back < settings,
                "IfAction closes the dialogue before the button runs"
            );
            one.send(close_interface()).await;
        } else if child < 0 {
            // Interrupted by a walk: processWalkPacket closes the options
            // chatbox (not walkable) and the dialogue, then walks.
            one.send(actions::worldspace_walk(
                destination[0],
                destination[1],
                false,
            ))
            .await;
            one.until(Duration::from_secs(10), "the walk off the stairs", |c| {
                c.position() != at
            })
            .await;
            one.pump(Duration::from_secs(3)).await;
            let closes = closes_from(&one, frames);
            eprintln!(
                "stairwalk: at {:?}, closes {closes:?}, scripts {:?}",
                one.position(),
                scripts_from(&one, frames)
            );
            assert!(
                chatbox_restored(&one, frames).is_some(),
                "the walk closed the options and the dialogue: {closes:?}"
            );
            assert_eq!(one.position(), destination, "stairwalk walked off");
        } else {
            one.send(continue_option(228, child)).await;
            one.until(Duration::from_secs(10), "the chosen floor", |c| {
                c.players.plane == destination[2]
            })
            .await;
            assert!(
                chatbox_restored(&one, frames).is_some(),
                "end(): the options closed and the chatbox back to 137"
            );
            // The rebuild after the climb (the client's base follows).
            one.pump(Duration::from_secs(1)).await;
            let [x, y, _] = one.position();
            assert_eq!(
                [x, y, one.players.plane],
                destination,
                "{name}: the staircase's destination tile"
            );
        }
        // The dialogue is cleared: another Continue on the options climbs
        // nowhere.
        let plane = one.players.plane;
        let [x, y, _] = one.position();
        let late = one.frames.len();
        let texts = one.texts.len();
        one.send(continue_option(228, 2)).await;
        one.pump(Duration::from_secs(2)).await;
        let [x2, y2, _] = one.position();
        eprintln!(
            "{name}: after the late Continue: closes {:?}, scripts {:?}",
            closes_from(&one, late),
            scripts_from(&one, late)
        );
        // A ClimbDialogue left behind would run `end()` again (its close and
        // script 101) and could offer the options again.
        assert!(
            chatbox_restored(&one, late).is_none(),
            "{name}: no dialogue left to end"
        );
        assert!(
            !offered(&one, texts),
            "{name}: the options are not offered again"
        );
        assert_eq!(
            [x2, y2, one.players.plane],
            [x, y, plane],
            "{name}: a Continue after the dialogue ended does nothing"
        );
        eprintln!(
            "{name}: Climb on the staircase 36777 offered Climb Up./Climb Down.; {} at {:?} on plane {}",
            match child {
                0 => "a settings button closed the dialogue; stayed".to_owned(),
                -1 => "a walk closed the dialogue and walked off".to_owned(),
                c => format!("option {c} climbed"),
            },
            [x2, y2],
            one.players.plane
        );
        one.writer.close(1000, "logout").await.unwrap();
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
}
/// DialoguePlugin.close's `closeChatbox()` then `openChatbox(137)`: the
/// options chatbox closed (149 to the chatbox pane's child 12) and script
/// 101 (137 is opened without a packet when the closed chatbox was a
/// dialogue); the frame number of the script.
fn chatbox_restored(c: &Client, from: usize) -> Option<usize> {
    let closed = closes_from(c, from)
        .into_iter()
        .find(|(_, ch)| *ch == 12)?
        .0;
    scripts_from(c, closed)
        .into_iter()
        .find(|(_, id)| *id == 101)
        .map(|(n, _)| n)
}
/// The staircase 36777 on Lumbridge castle's middle floor.
const STAIRS: [i32; 2] = [3204, 3229];
/// Where `stairwalk` walks while the options are up (three tiles south).
const WALKED_OFF: [i32; 3] = [3206, 3226, 1];
/// Where its Climb Up. and Climb Down. choices land.
const CLIMBED_UP: [i32; 3] = [3206, 3229, 2];
const CLIMBED_DOWN: [i32; 3] = [3206, 3229, 0];

/// Item on an NPC and on scenery (`processUseWith`): no listener, plugin or
/// UseWithHandler takes a bronze dagger on Lumbridge's shop keeper or on the
/// ladder 36768, so `UseWithHandler.run` runs its `MovementPulse` toward the
/// node (`UseWithHandler$1`): the player walks next to it, then "Nothing
/// interesting happens." on arrival, not before.
async fn use_with_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let nothing = "Nothing interesting happens.";
    // On an NPC: the shop keeper (520) a few tiles north.
    let start = [3214, 3241, 0];
    write_save(&players, "traceone", "useone", start, &[(0, 1205, 1)]);
    let (code, one) = Client::login(address, "useone").await;
    assert_eq!(code, 2, "useone's login");
    let mut one = one.unwrap();
    one.until(Duration::from_secs(10), "useone's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let keeper = |c: &Client| {
        c.npcs
            .actors
            .iter()
            .find(|(_, n)| n.type_id == 520)
            .map(|(i, _)| *i as i32)
    };
    one.until(Duration::from_secs(15), "the shop keeper", |c| {
        keeper(c).is_some()
    })
    .await;
    let index = keeper(&one).unwrap();
    // Where the shop keeper stood when the dagger was used on it.
    let clicked = {
        let base = one.base.unwrap();
        let tile = one.npcs.actors.get(&(index as usize)).unwrap().tile;
        [base[0] + tile[0], base[1] + tile[1]]
    };
    let from = one.messages.len();
    one.send(use_with_npc(1205, 0, index)).await;
    one.until(Duration::from_secs(20), "nothing interesting (NPC)", |c| {
        c.messages[from..].iter().any(|(_, m)| m == nothing)
    })
    .await;
    // Where both stand when the message came (the shop keeper wanders: it
    // may take its own step in the arrival's tick).
    let at = one.position();
    let base = one.base.unwrap();
    let tile = one.npcs.actors.get(&(index as usize)).unwrap().tile;
    let keeper_at = [base[0] + tile[0], base[1] + tile[1], base[2]];
    eprintln!(
        "useone used the dagger on the shop keeper (index {index}) at {keeper_at:?}: walked {start:?} -> {at:?}"
    );
    assert_ne!(at, start, "useone walked toward the shop keeper");
    let with = one.messages[from..]
        .iter()
        .find(|(_, m)| m.starts_with("With: "))
        .map(|(_, m)| m.clone());
    eprintln!("useone's debug line: {with:?}");
    // The debug line carries the shop keeper's tile when the walk arrived.
    // A shop keeper standing still is reached from a tile next to it
    // (DestinationFlag.ENTITY; a mover inside it steps out first). The shop
    // keeper wanders, and MovementPulse leads a walking target
    // (checkForEntityPathInterrupt) and reaches it from a tile around the
    // led point, so the arrival is one to three tiles from it, or none when
    // the shop keeper's own step in that tick took it onto useone's tile:
    // the led-point test (`radius` 1 while the target has a path) does not
    // look at the target's tile.
    let with = with.expect("useone's debug line for the shop keeper");
    let tile: Vec<i32> = with
        .strip_prefix("With: NPC 520, [")
        .and_then(|rest| rest.strip_suffix(&format!("], {index}")))
        .unwrap_or_else(|| panic!("useone's debug line: {with}"))
        .split(", ")
        .map(|n| n.parse().unwrap())
        .collect();
    let arrival = (at[0] - tile[0]).abs().max((at[1] - tile[1]).abs());
    assert!(
        (1..=3).contains(&arrival) || (arrival == 0 && tile[..2] != clicked),
        "useone near the shop keeper at arrival, not {arrival} tiles from {tile:?} (it stood at {clicked:?} when used on)"
    );
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // On another player: usethree walks to usefour, three tiles east.
    let start = [3222, 3219, 0];
    write_save(&players, "traceone", "usethree", start, &[(0, 1205, 1)]);
    write_save(&players, "traceone", "usefour", [3225, 3219, 0], &[]);
    let (code, four) = Client::login(address, "usefour").await;
    assert_eq!(code, 2, "usefour's login");
    let mut four = four.unwrap();
    four.until(Duration::from_secs(10), "usefour's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let (code, three) = Client::login(address, "usethree").await;
    assert_eq!(code, 2, "usethree's login");
    let mut three = three.unwrap();
    three
        .until(Duration::from_secs(10), "usethree's rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    let from = three.messages.len();
    three.send(use_with_player(1205, 0, four.index)).await;
    three
        .until(
            Duration::from_secs(20),
            "nothing interesting (player)",
            |c| c.messages[from..].iter().any(|(_, m)| m == nothing),
        )
        .await;
    let at = three.position();
    eprintln!("usethree used the dagger on usefour at [3225, 3219, 0]: walked {start:?} -> {at:?}");
    assert_ne!(at, start, "usethree walked toward usefour");
    assert!(
        (at[0] - 3225).abs().max((at[1] - 3219).abs()) <= 1,
        "usethree beside usefour"
    );
    assert!(
        three.messages[from..]
            .iter()
            .any(|(_, m)| m == "With: Player [name=usefour, getRights()=ADMINISTRATOR]"),
        "usethree's debug line for usefour: {:?}",
        &three.messages[from..]
    );
    three.writer.close(1000, "logout").await.unwrap();
    four.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // On scenery: the ladder 36768 east of the castle, from two tiles west
    // and one south (the walk goes round to the ladder's north side).
    let start = [3227, 3212, 0];
    write_save(&players, "traceone", "usetwo", start, &[(0, 1205, 1)]);
    let (code, two) = Client::login(address, "usetwo").await;
    assert_eq!(code, 2, "usetwo's login");
    let mut two = two.unwrap();
    two.until(Duration::from_secs(10), "usetwo's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let from = two.messages.len();
    two.send(use_with_scenery(1205, 0, 36768, 3229, 3213)).await;
    two.until(
        Duration::from_secs(20),
        "nothing interesting (scenery)",
        |c| c.messages[from..].iter().any(|(_, m)| m == nothing),
    )
    .await;
    let at = two.position();
    eprintln!(
        "usetwo used the dagger on the ladder 36768 at [3229, 3213, 0]: walked {start:?} -> {at:?}"
    );
    assert_eq!(at, [3229, 3214, 0], "usetwo beside the ladder, on plane 0");
    // The test accounts have debug mode on: UseWithHandler$1's debug lines
    // (Item.toString and Scenery.toString) come before the message.
    let lines: Vec<&str> = two.messages[from..]
        .iter()
        .map(|(_, m)| m.as_str())
        .collect();
    assert_eq!(
        lines,
        [
            "Unhandled use with interaction:",
            "Used: Item id=1205, name=Bronze dagger, amount=1",
            "With: [Scenery 36768, [3229, 3213, 0], type=10, rot=0]",
            nothing,
        ],
        "usetwo's messages"
    );
    two.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
    use_content_scenario(address, saves).await;
    use_cook_scenario(address, saves).await;
    use_milk_scenario(address, saves).await;
    use_chest_scenario(address, saves).await;
    use_smelt_scenario(address, saves).await;
    use_smith_scenario(address, saves).await;
    use_object_scenario(address, saves).await;
    use_chop_scenario(address, saves).await;
}

/// Cooking (`world::cooking`, docs/cooking.md) at the fire 5631 west of
/// Lumbridge: a bowl of water and one cooked meat (no roll: hot water and
/// burnt meat), then three raw shrimps through the "How many would you like
/// to cook?" chatbox (307) with "All" (each shrimp is cooked or burnt by
/// its roll at cooking level 1).
/// ChestKeyListener: the chest key on the pirate chest 2079 upstairs in the
/// Blue Moon Inn (`SceneryBuilder.replace` for three ticks).
async fn use_chest_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let held = |c: &Client, id: i32| {
        c.containers
            .get(&93)
            .map(|slots| slots.values().filter(|(item, _)| *item == id).count())
            .unwrap_or(0)
    };
    let start = [3218, 3395, 1];
    write_save(&players, "traceone", "usechest", start, &[(0, 432, 1)]);
    let (code, chest) = Client::login(address, "usechest").await;
    assert_eq!(code, 2, "usechest's login");
    let mut chest = chest.unwrap();
    chest
        .until(Duration::from_secs(10), "usechest's rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    let from = chest.messages.len();
    let frames = chest.frames.len();
    chest.send(use_with_scenery(432, 0, 2079, 3219, 3396)).await;
    chest
        .until_pinging(Duration::from_secs(20), "the pirate message", |c| {
            held(c, 433) == 1 && held(c, 432) == 0
        })
        .await;
    let lines: Vec<&str> = chest.messages[from..]
        .iter()
        .map(|(_, m)| m.as_str())
        .filter(|m| m.contains("chest"))
        .collect();
    assert_eq!(
        lines,
        [
            "You unlock the chest.",
            "All that's in the chest is a message...",
            "You take the message from the chest."
        ],
        "usechest's messages"
    );
    // The open chest 2080 for three ticks, then the closed one again: two
    // chunk update batches (230), the replacement and the restoration.
    chest
        .until_pinging(Duration::from_secs(20), "the chest closes again", |c| {
            c.frames[frames..]
                .iter()
                .filter(|f| f.opcode == 230)
                .count()
                >= 2
        })
        .await;
    // Each batch deletes the object (195) and adds one (179), whose id is
    // the last two bytes (`p2add`): 2080, then 2079 again.
    let added: Vec<i32> = chest.frames[frames..]
        .iter()
        .filter(|f| f.opcode == 230)
        .map(|f| {
            let n = f.payload.len();
            assert!(f.payload.contains(&195) && f.payload.contains(&179));
            (i32::from(f.payload[n - 2]) << 8) | i32::from(f.payload[n - 1].wrapping_sub(128))
        })
        .collect();
    assert_eq!(added[..2], [2080, 2079], "usechest's object updates");
    eprintln!("usechest opened the chest 2079 (2080 for three ticks) and took the message");
    chest.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// FurnaceOptionPlugin, SmeltingInterface and SmeltingPulse at the Al
/// Kharid furnace 11666: an ore used on it (SmeltUseWithHandler through
/// `UseWithHandler.HANDLERS`), then its "Smelt" option, each followed by a
/// bronze button of the chatbox 311.
async fn use_smelt_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let held = |c: &Client, id: i32| {
        c.containers
            .get(&93)
            .map(|slots| slots.values().filter(|(item, _)| *item == id).count())
            .unwrap_or(0)
    };
    let start = [3274, 3187, 0];
    write_save(
        &players,
        "traceone",
        "usesmelt",
        start,
        &[(0, 436, 1), (1, 438, 1), (2, 436, 1), (3, 438, 1)],
    );
    let (code, smelt) = Client::login(address, "usesmelt").await;
    assert_eq!(code, 2, "usesmelt's login");
    let mut smelt = smelt.unwrap();
    smelt
        .until(Duration::from_secs(10), "usesmelt's rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    let from = smelt.messages.len();
    // Tin ore on the furnace: the chatbox, then bronze's "1" (button 16).
    let opened = smelt.opened.len();
    smelt
        .send(use_with_scenery(438, 1, 11666, 3272, 3185))
        .await;
    smelt
        .until(Duration::from_secs(20), "the smelting chatbox", |c| {
            c.opened[opened..].iter().any(|(_, id)| *id == 311)
        })
        .await;
    smelt.send(button(311, 16)).await;
    smelt
        .until_pinging(Duration::from_secs(30), "the first bronze bar", |c| {
            held(c, 2349) == 1
        })
        .await;
    assert_eq!(
        (held(&smelt, 436), held(&smelt, 438)),
        (1, 1),
        "one bar's ores are gone"
    );
    // The option, then bronze's "5" (button 15): the pulse smelts the one
    // bar the ores are for and stops.
    let opened = smelt.opened.len();
    smelt.send(scenery_option2(11666, 3272, 3185)).await;
    smelt
        .until(Duration::from_secs(20), "the smelting chatbox again", |c| {
            c.opened[opened..].iter().any(|(_, id)| *id == 311)
        })
        .await;
    smelt.send(button(311, 15)).await;
    smelt
        .until_pinging(Duration::from_secs(30), "the second bronze bar", |c| {
            held(c, 2349) == 2 && held(c, 436) == 0 && held(c, 438) == 0
        })
        .await;
    smelt
        .until_pinging(Duration::from_secs(30), "the ores ran out", |c| {
            c.messages[from..]
                .iter()
                .any(|(_, m)| m == "You do not have the required ores to make this bar.")
        })
        .await;
    let lines: Vec<&str> = smelt.messages[from..]
        .iter()
        .map(|(_, m)| m.as_str())
        .collect();
    for (line, count) in [
        (
            "You place the required ores and attempt to create a bar of Bronze.",
            2,
        ),
        ("You retrieve a bar of bronze.", 2),
    ] {
        assert_eq!(
            lines.iter().filter(|m| **m == line).count(),
            count,
            "usesmelt's messages: {lines:?}"
        );
    }
    assert!(
        lines
            .iter()
            .any(|m| m.starts_with("Handler=SmeltUseWithHandler, used item=")),
        "the smelt handler's debug line: {lines:?}"
    );
    eprintln!(
        "usesmelt smelted two bronze bars at the furnace 11666 from {:?}",
        smelt.position()
    );
    smelt.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// SmithingPlugin, SmithingBuilder, SmithingInterface and SmithingPulse at
/// a Varrock anvil 2783: a bronze bar used on it (SmithingPlugin through
/// `UseWithHandler.HANDLERS`) opens the interface 300, whose dagger buttons
/// smith one dagger, then the rest of the bars.
async fn use_smith_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let held = |c: &Client, id: i32| {
        c.containers
            .get(&93)
            .map(|slots| slots.values().filter(|(item, _)| *item == id).count())
            .unwrap_or(0)
    };
    let start = [3186, 3424, 0];
    write_save(
        &players,
        "traceone",
        "usesmith",
        start,
        &[(0, 2347, 1), (1, 2349, 1), (2, 2349, 1), (3, 2349, 1)],
    );
    let (code, smith) = Client::login(address, "usesmith").await;
    assert_eq!(code, 2, "usesmith's login");
    let mut smith = smith.unwrap();
    smith
        .until(Duration::from_secs(10), "usesmith's rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    let from = smith.messages.len();
    // A bar on the anvil: the interface, then the dagger's "1" (button 24).
    let opened = smith.opened.len();
    smith
        .send(use_with_scenery(2349, 1, 2783, 3188, 3424))
        .await;
    smith
        .until(Duration::from_secs(20), "the smithing interface", |c| {
            c.opened[opened..].iter().any(|(_, id)| *id == 300)
        })
        .await;
    assert!(
        smith
            .texts
            .iter()
            .any(|(_, _, text)| text == "Bronze Smithing"),
        "the interface names the metal"
    );
    assert!(
        smith
            .texts
            .iter()
            .any(|(_, _, text)| text == "<col=FFFFFF>Dagger"),
        "the dagger's name is white at level 1"
    );
    smith.send(button(300, 24)).await;
    smith
        .until_pinging(Duration::from_secs(30), "the first dagger", |c| {
            held(c, 1205) == 1
        })
        .await;
    assert_eq!(held(&smith, 2349), 2, "one bar is gone");
    // Again, with the dagger's "5" (button 23): five daggers are not
    // covered, so the amount becomes the two bars left.
    let opened = smith.opened.len();
    let slot = smith.containers[&93]
        .iter()
        .find(|(_, (item, _))| *item == 2349)
        .map(|(slot, _)| *slot)
        .expect("a bar is left");
    smith
        .send(use_with_scenery(2349, slot, 2783, 3188, 3424))
        .await;
    smith
        .until(
            Duration::from_secs(20),
            "the smithing interface again",
            |c| c.opened[opened..].iter().any(|(_, id)| *id == 300),
        )
        .await;
    smith.send(button(300, 23)).await;
    smith
        .until_pinging(Duration::from_secs(40), "three daggers", |c| {
            held(c, 1205) == 3 && held(c, 2349) == 0
        })
        .await;
    let lines: Vec<&str> = smith.messages[from..]
        .iter()
        .map(|(_, m)| m.as_str())
        .collect();
    assert_eq!(
        lines
            .iter()
            .filter(|m| **m == "You hammer the bronze and make a bronze dagger.")
            .count(),
        3,
        "usesmith's messages: {lines:?}"
    );
    assert!(
        lines
            .iter()
            .any(|m| m.starts_with("Handler=SmithingPlugin, used item=")),
        "the smithing handler's debug line: {lines:?}"
    );
    eprintln!(
        "usesmith smithed three bronze daggers at the anvil 2783 at [3188, 3424, 0]: walked {start:?} -> {:?}",
        smith.position()
    );
    smith.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// Five small item-on-object listeners (`world::item_on_object`,
/// docs/item-on-object.md): `usesap` by the tree 1278 east of Lumbridge
/// castle (a herring on it, the knife for a bucket of sap, the sap's
/// "empty"), `usepoison` at the Draynor Manor fountain 153 (the poisoned
/// fish food once, then "dead already") and `usecheese` at the Falador
/// hairdresser's treadmill 11677.
async fn use_object_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let held = |c: &Client, id: i32| {
        c.containers
            .get(&93)
            .map(|slots| slots.values().filter(|(item, _)| *item == id).count())
            .unwrap_or(0)
    };
    let said =
        |c: &Client, from: usize, line: &str| c.messages[from..].iter().any(|(_, m)| m == line);
    let slot_of = |c: &Client, id: i32| {
        c.containers[&93]
            .iter()
            .find(|(_, (item, _))| *item == id)
            .map(|(slot, _)| *slot)
            .expect("the item is held")
    };

    let start = [3223, 3232, 0];
    write_save(
        &players,
        "traceone",
        "usesap",
        start,
        &[(0, 946, 1), (1, 1925, 1), (2, 347, 1)],
    );
    let (code, sap) = Client::login(address, "usesap").await;
    assert_eq!(code, 2, "usesap's login");
    let mut sap = sap.unwrap();
    sap.until(Duration::from_secs(10), "usesap's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let from = sap.messages.len();
    sap.send(use_with_scenery(347, 2, 1278, 3225, 3232)).await;
    sap.until(Duration::from_secs(20), "the herring joke", |c| {
        said(c, from, "This is not the mightiest tree in the forest.")
    })
    .await;
    sap.send(use_with_scenery(946, 0, 1278, 3225, 3232)).await;
    sap.until_pinging(Duration::from_secs(20), "the bucket of sap", |c| {
        held(c, 4687) == 1 && held(c, 1925) == 0
    })
    .await;
    assert!(
        said(
            &sap,
            from,
            "You cut the tree and allow its sap to drip down into your bucket."
        ),
        "usesap's messages: {:?}",
        &sap.messages[from..]
    );
    let slot = slot_of(&sap, 4687);
    sap.send(item_option4(4687, slot)).await;
    sap.until(Duration::from_secs(10), "the emptied bucket", |c| {
        held(c, 1925) == 1 && held(c, 4687) == 0
    })
    .await;
    assert_eq!(slot_of(&sap, 1925), slot, "the bucket is in the sap's slot");
    assert!(
        said(
            &sap,
            from,
            "You empty the contents of the bucket on the floor."
        ),
        "usesap's messages: {:?}",
        &sap.messages[from..]
    );
    assert!(
        !said(&sap, from, "You need a bucket to do that."),
        "a bucket was held"
    );
    eprintln!(
        "usesap collected sap from the tree 1278 at [3225, 3232, 0] and emptied it: walked {start:?} -> {:?}",
        sap.position()
    );
    sap.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    let start = [3085, 3332, 0];
    write_save(
        &players,
        "traceone",
        "usepoison",
        start,
        &[(0, 274, 1), (1, 274, 1)],
    );
    let (code, poison) = Client::login(address, "usepoison").await;
    assert_eq!(code, 2, "usepoison's login");
    let mut poison = poison.unwrap();
    poison
        .until(Duration::from_secs(10), "usepoison's rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    let from = poison.messages.len();
    poison.send(use_with_scenery(274, 0, 153, 3087, 3334)).await;
    poison
        .until_pinging(Duration::from_secs(30), "the dead piranhas", |c| {
            said(c, from, "... then die and float to the surface.")
        })
        .await;
    let lines: Vec<&str> = poison.messages[from..]
        .iter()
        .map(|(_, m)| m.as_str())
        .filter(|m| !m.starts_with("Handler="))
        .collect();
    assert_eq!(
        lines,
        [
            "You pour the poisoned fish food into the fountain.",
            "The piranhas start eating the food...",
            "... then die and float to the surface.",
        ],
        "usepoison's messages"
    );
    assert_eq!(held(&poison, 274), 1, "one fish food is gone");
    let from = poison.messages.len();
    poison.send(use_with_scenery(274, 1, 153, 3087, 3334)).await;
    poison
        .until_pinging(Duration::from_secs(20), "the second pour's answer", |c| {
            said(c, from, "The piranhas are dead already.")
        })
        .await;
    assert_eq!(held(&poison, 274), 1, "the second fish food stays");
    eprintln!(
        "usepoison poisoned the fountain 153 at [3087, 3334, 0] once: walked {start:?} -> {:?}",
        poison.position()
    );
    let before = save_stamp(&players, "usepoison");
    poison.writer.close(1000, "logout").await.unwrap();
    // `/save:piranhas-killed` went into the save.
    logout_save(
        &players,
        "usepoison",
        before,
        "piranhas-killed",
        None,
        |s| s.to_string().contains("piranhas-killed"),
    )
    .await;

    let start = [2946, 3379, 0];
    write_save(&players, "traceone", "usecheese", start, &[(0, 1985, 1)]);
    let (code, cheese) = Client::login(address, "usecheese").await;
    assert_eq!(code, 2, "usecheese's login");
    let mut cheese = cheese.unwrap();
    cheese
        .until(Duration::from_secs(10), "usecheese's rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    let from = cheese.messages.len();
    cheese
        .send(use_with_scenery(1985, 0, 11677, 2948, 3380))
        .await;
    cheese
        .until_pinging(Duration::from_secs(30), "the thrown cheese", |c| {
            said(
                c,
                from,
                "You throw the cheese to Ridgeley, for which he appears grateful.",
            )
        })
        .await;
    assert_eq!(held(&cheese, 1985), 0, "the cheese is gone");
    // The lambda answers false before its task runs; the scenery path of
    // `InteractionListeners.run` ignores the answer, so nothing else is said.
    assert!(
        !said(&cheese, from, "Nothing interesting happens."),
        "usecheese's messages: {:?}",
        &cheese.messages[from..]
    );
    assert!(
        said(&cheese, from, "Achievement Diary has been updated."),
        "the Falador task is finished: {:?}",
        &cheese.messages[from..]
    );
    eprintln!(
        "usecheese threw cheese at the treadmill 11677 at [2948, 3380, 0]: walked {start:?} -> {:?}",
        cheese.position()
    );
    cheese.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // CoalTruckListener: the Seers' Village truck 2114 at [2696, 3504, 0],
    // its two scenery options and coal used on it.
    let read = |c: &Client, from: usize, what: &str| {
        c.texts[from..].iter().any(|(_, _, t)| t.contains(what))
    };
    let start = [2694, 3505, 0];
    write_save(
        &players,
        "traceone",
        "usecoal",
        start,
        &[(0, 453, 1), (1, 453, 1), (2, 453, 1)],
    );
    let (code, coal) = Client::login(address, "usecoal").await;
    assert_eq!(code, 2, "usecoal's login");
    let mut coal = coal.unwrap();
    coal.until(Duration::from_secs(10), "usecoal's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let from = coal.texts.len();
    coal.send(scenery_option2(2114, 2696, 3504)).await;
    coal.until_pinging(Duration::from_secs(20), "the empty truck's load", |c| {
        read(c, from, "There is currently 0 coal in the truck.")
    })
    .await;
    // Every coal held goes in, not only the one used.
    coal.send(use_with_scenery(453, 0, 2114, 2696, 3504)).await;
    coal.until_pinging(Duration::from_secs(20), "the deposited coal", |c| {
        held(c, 453) == 0
    })
    .await;
    let from = coal.texts.len();
    coal.send(scenery_option2(2114, 2696, 3504)).await;
    coal.until_pinging(Duration::from_secs(20), "the truck's load", |c| {
        read(c, from, "There is currently 3 coal in the truck.")
    })
    .await;
    coal.send(scenery_option1(2114, 2696, 3504)).await;
    coal.until_pinging(Duration::from_secs(20), "the removed coal", |c| {
        held(c, 453) == 3
    })
    .await;
    let from = coal.texts.len();
    coal.send(scenery_option1(2114, 2696, 3504)).await;
    coal.until_pinging(Duration::from_secs(20), "the empty truck", |c| {
        read(c, from, "The coal truck is empty.")
    })
    .await;
    let slot = slot_of(&coal, 453);
    coal.send(use_with_scenery(453, slot, 2114, 2696, 3504))
        .await;
    coal.until_pinging(Duration::from_secs(20), "the second deposit", |c| {
        held(c, 453) == 0
    })
    .await;
    eprintln!(
        "usecoal filled and emptied the coal truck 2114 at [2696, 3504, 0]: walked {start:?} -> {:?}",
        coal.position()
    );
    let before = save_stamp(&players, "usecoal");
    coal.writer.close(1000, "logout").await.unwrap();
    // `/save:coal-truck-inventory` went into the save.
    logout_save(
        &players,
        "usecoal",
        before,
        "coal-truck-inventory",
        None,
        |s| s.to_string().contains("coal-truck-inventory"),
    )
    .await;

    // KaramjaBananaCrateListener: Luthas' crate 2072 at [2943, 3151, 0]
    // with the task given in the save's GlobalData.
    let start = [2941, 3150, 0];
    write_save_with(
        &players,
        "traceone",
        "usecrate",
        start,
        &[(0, 1963, 1), (1, 1963, 1), (2, 1963, 1), (3, 431, 1)],
        |save| save["globalData"]["luthasTask"] = Value::Bool(true),
    );
    let (code, banana) = Client::login(address, "usecrate").await;
    assert_eq!(code, 2, "usecrate's login");
    let mut banana = banana.unwrap();
    banana
        .until(Duration::from_secs(10), "usecrate's rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    let from = banana.messages.len();
    banana.send(scenery_option1(2072, 2943, 3151)).await;
    banana
        .until_pinging(Duration::from_secs(20), "the empty crate", |c| {
            said(c, from, "The crate is completely empty.")
        })
        .await;
    let texts = banana.texts.len();
    banana
        .send(use_with_scenery(1963, 0, 2072, 2943, 3151))
        .await;
    banana
        .until_pinging(Duration::from_secs(20), "the packed banana", |c| {
            held(c, 1963) == 2 && read(c, texts, "You pack a banana into the crate.")
        })
        .await;
    // The two-tick lock of the pack ends before the next option.
    tokio::time::sleep(Duration::from_secs(2)).await;
    banana.send(scenery_option1(2072, 2943, 3151)).await;
    banana
        .until_pinging(Duration::from_secs(20), "the crate's count", |c| {
            said(c, from, "The crate has 1 banana inside.")
        })
        .await;
    banana.send(scenery_option2(2072, 2943, 3151)).await;
    banana
        .until_pinging(Duration::from_secs(20), "the filled crate", |c| {
            held(c, 1963) == 0 && said(c, from, "You pack all your bananas into the crate.")
        })
        .await;
    tokio::time::sleep(Duration::from_secs(2)).await;
    let texts = banana.texts.len();
    banana
        .send(use_with_scenery(431, 3, 2072, 2943, 3151))
        .await;
    banana
        .until_pinging(Duration::from_secs(20), "the stashed rum", |c| {
            held(c, 431) == 0 && read(c, texts, "You stash the rum in the crate.")
        })
        .await;
    eprintln!(
        "usecrate packed three bananas and the rum into the crate 2072 at [2943, 3151, 0]: walked {start:?} -> {:?}",
        banana.position()
    );
    // The 50-tick autosave can already hold the bananas without the rum.
    let before = save_stamp(&players, "usecrate");
    banana.writer.close(1000, "logout").await.unwrap();
    logout_save(
        &players,
        "usecrate",
        before,
        "the bananas in GlobalData and stashed-rum",
        None,
        |s| s["globalData"]["karamjaBananas"] == "3" && s.to_string().contains("stashed-rum"),
    )
    .await;

    // SwampHoleRopeListener: the dark hole 5947 at [3169, 3172, 0].
    let start = [3167, 3172, 0];
    write_save(
        &players,
        "traceone",
        "userope",
        start,
        &[(0, 954, 1), (1, 954, 1)],
    );
    let (code, rope) = Client::login(address, "userope").await;
    assert_eq!(code, 2, "userope's login");
    let mut rope = rope.unwrap();
    rope.until(Duration::from_secs(10), "userope's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let texts = rope.texts.len();
    rope.send(use_with_scenery(954, 0, 5947, 3169, 3172)).await;
    rope.until_pinging(Duration::from_secs(20), "the tied rope", |c| {
        held(c, 954) == 1 && read(c, texts, "You tie the rope to the top of the entrance")
    })
    .await;
    let texts = rope.texts.len();
    rope.send(use_with_scenery(954, 1, 5947, 3169, 3172)).await;
    rope.until_pinging(Duration::from_secs(20), "the second rope's answer", |c| {
        read(c, texts, "There is already a rope tied to the entrance.")
    })
    .await;
    assert_eq!(held(&rope, 954), 1, "the second rope stays");
    eprintln!(
        "userope tied a rope to the dark hole 5947 at [3169, 3172, 0]: walked {start:?} -> {:?}",
        rope.position()
    );
    let before = save_stamp(&players, "userope");
    rope.writer.close(1000, "logout").await.unwrap();
    logout_save(
        &players,
        "userope",
        before,
        "the rope in GlobalData",
        None,
        |s| s["globalData"]["lumbridgeRope"] == true,
    )
    .await;
}

/// AxeOnTree and WoodcuttingSkillPulse (`world::gathering::woodcutting`
/// over the live world): `usechop` uses a bronze axe on the tree 1276 north
/// of Lumbridge castle until it has logs, then stands still (the tree fell).
async fn use_chop_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let held = |c: &Client, id: i32| {
        c.containers
            .get(&93)
            .map(|slots| slots.values().filter(|(item, _)| *item == id).count())
            .unwrap_or(0)
    };
    let said =
        |c: &Client, from: usize, line: &str| c.messages[from..].iter().any(|(_, m)| m == line);
    let start = [3224, 3248, 0];
    write_save(&players, "traceone", "usechop", start, &[(0, 1351, 1)]);
    let (code, chop) = Client::login(address, "usechop").await;
    assert_eq!(code, 2, "usechop's login");
    let mut chop = chop.unwrap();
    chop.until(Duration::from_secs(10), "usechop's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let from = chop.messages.len();
    let before = chop.skills.get(&8).map_or(0, |s| s.1);
    chop.send(use_with_scenery(1351, 0, 1276, 3226, 3248)).await;
    chop.until_pinging(Duration::from_secs(20), "the first swing", |c| {
        said(c, from, "You swing your axe at the tree...")
    })
    .await;
    // Level 1 with a bronze axe: a roll every four ticks.
    chop.until_pinging(Duration::from_secs(120), "the logs", |c| held(c, 1511) == 1)
        .await;
    assert!(
        said(&chop, from, "You get some logs."),
        "usechop's messages: {:?}",
        &chop.messages[from..]
    );
    let after = chop.skills.get(&8).map_or(0, |s| s.1);
    assert!(
        after > before,
        "woodcutting experience rose ({before} -> {after})"
    );
    // A normal tree always falls: the pulse ended, so no second log comes.
    for _ in 0..40 {
        chop.pump(Duration::from_millis(200)).await;
    }
    assert_eq!(held(&chop, 1511), 1, "one log from one tree");
    eprintln!(
        "usechop chopped the tree 1276 at [3226, 3248, 0] with a bronze axe: walked {start:?} -> {:?}, woodcutting experience {before} -> {after}",
        chop.position()
    );
    chop.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The gathering listeners' interaction scripts, run by the player's
/// ScriptProcessor (`world::live::scripts`): `chopdown` takes the "Chop
/// down" option of the tree 1278 east of Lumbridge castle
/// (WoodcuttingListener) with a bronze axe in the inventory.
async fn gather_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let held = |c: &Client, id: i32| {
        c.containers
            .get(&93)
            .map(|slots| slots.values().filter(|(item, _)| *item == id).count())
            .unwrap_or(0)
    };
    let said =
        |c: &Client, from: usize, line: &str| c.messages[from..].iter().any(|(_, m)| m == line);
    let start = [3223, 3232, 0];
    write_save(&players, "traceone", "chopdown", start, &[(0, 1351, 1)]);
    let (code, chop) = Client::login(address, "chopdown").await;
    assert_eq!(code, 2, "chopdown's login");
    let mut chop = chop.unwrap();
    chop.until(Duration::from_secs(10), "chopdown's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let from = chop.messages.len();
    let before = chop.skills.get(&8).map_or(0, |s| s.1);
    chop.send(scenery_option1(1278, 3225, 3232)).await;
    chop.until_pinging(Duration::from_secs(20), "the first swing", |c| {
        said(c, from, "You swing your axe at the tree...")
    })
    .await;
    assert_ne!(chop.position(), start, "chopdown walked to the tree");
    // Level 1 with a bronze axe: a roll every four ticks.
    chop.until_pinging(Duration::from_secs(120), "the logs", |c| held(c, 1511) == 1)
        .await;
    assert!(
        said(&chop, from, "You get some logs."),
        "chopdown's messages: {:?}",
        &chop.messages[from..]
    );
    let after = chop.skills.get(&8).map_or(0, |s| s.1);
    assert!(
        after > before,
        "woodcutting experience rose ({before} -> {after})"
    );
    // A normal tree always falls: the script cleared itself, so no second
    // log comes and nothing more is said. (The opening line itself can
    // come twice: the script first runs within its distance of the walk's
    // end, and restarts once the player has stepped there.)
    let lines = chop.messages.len();
    for _ in 0..40 {
        chop.pump(Duration::from_millis(200)).await;
    }
    assert_eq!(held(&chop, 1511), 1, "one log from one tree");
    assert_eq!(
        chop.messages.len(),
        lines,
        "chopdown's messages after the tree fell: {:?}",
        &chop.messages[from..]
    );
    eprintln!(
        "chopdown chopped down the tree 1278 at [3225, 3232, 0] with a bronze axe: walked {start:?} -> {:?}, woodcutting experience {before} -> {after}",
        chop.position()
    );
    chop.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // ProspectListener and MiningListener: the tin rock 11933 in the
    // Lumbridge swamp mine, prospected and then mined with a bronze pickaxe.
    let start = [3226, 3146, 0];
    write_save(&players, "traceone", "minerock", start, &[(0, 1265, 1)]);
    let (code, mine) = Client::login(address, "minerock").await;
    assert_eq!(code, 2, "minerock's login");
    let mut mine = mine.unwrap();
    mine.until(Duration::from_secs(10), "minerock's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let from = mine.messages.len();
    mine.send(scenery_option2(11933, 3224, 3146)).await;
    mine.until_pinging(Duration::from_secs(20), "the prospect's answer", |c| {
        said(c, from, "This rock contains tin ore.")
    })
    .await;
    assert!(
        said(&mine, from, "You examine the rock for ores..."),
        "minerock's messages: {:?}",
        &mine.messages[from..]
    );
    assert_ne!(mine.position(), start, "minerock walked to the rock");
    let before = mine.skills.get(&14).map_or(0, |s| s.1);
    mine.send(scenery_option1(11933, 3224, 3146)).await;
    mine.until_pinging(Duration::from_secs(20), "the first swing", |c| {
        said(c, from, "You swing your pickaxe at the rock.")
    })
    .await;
    // Level 1 with a bronze pickaxe: a roll every four ticks.
    mine.until_pinging(Duration::from_secs(300), "the tin ore", |c| {
        held(c, 438) == 1
    })
    .await;
    assert!(
        said(&mine, from, "You manage to mine some tin."),
        "minerock's messages: {:?}",
        &mine.messages[from..]
    );
    let after = mine.skills.get(&14).map_or(0, |s| s.1);
    assert!(
        after > before,
        "mining experience rose ({before} -> {after})"
    );
    // The rock is depleted: the script ended, so no second ore comes and
    // nothing more is said.
    let lines = mine.messages.len();
    for _ in 0..40 {
        mine.pump(Duration::from_millis(200)).await;
    }
    assert_eq!(held(&mine, 438), 1, "one ore from one rock");
    assert_eq!(
        mine.messages.len(),
        lines,
        "minerock's messages after the rock was mined: {:?}",
        &mine.messages[from..]
    );
    eprintln!(
        "minerock prospected and mined the tin rock 11933 at [3224, 3146, 0] with a bronze pickaxe: walked {start:?} -> {:?}, mining experience {before} -> {after}",
        mine.position()
    );
    mine.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // FishingListener: a net fishing spot (316) at Draynor, with a small
    // fishing net.
    let start = [3088, 3228, 0];
    write_save(&players, "traceone", "netfish", start, &[(0, 303, 1)]);
    let (code, fish) = Client::login(address, "netfish").await;
    assert_eq!(code, 2, "netfish's login");
    let mut fish = fish.unwrap();
    fish.until(Duration::from_secs(10), "netfish's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let spot = |c: &Client| {
        c.npcs
            .actors
            .iter()
            .find(|(_, n)| n.type_id == 316)
            .map(|(i, _)| *i as i32)
    };
    fish.until(Duration::from_secs(15), "a net fishing spot", |c| {
        spot(c).is_some()
    })
    .await;
    let index = spot(&fish).unwrap();
    let from = fish.messages.len();
    let before = fish.skills.get(&10).map_or(0, |s| s.1);
    fish.send(npc_option1(index)).await;
    fish.until_pinging(Duration::from_secs(20), "the cast", |c| {
        said(c, from, "You cast out your net...")
    })
    .await;
    // Level 1: a roll every five ticks.
    fish.until_pinging(Duration::from_secs(300), "the shrimps", |c| {
        held(c, 317) >= 1
    })
    .await;
    assert!(
        said(&fish, from, "You catch some shrimps."),
        "netfish's messages: {:?}",
        &fish.messages[from..]
    );
    let after = fish.skills.get(&10).map_or(0, |s| s.1);
    assert!(
        after > before,
        "fishing experience rose ({before} -> {after})"
    );
    // The script keeps running: a second catch comes without another click.
    fish.until_pinging(Duration::from_secs(300), "a second catch", |c| {
        held(c, 317) >= 2
    })
    .await;
    eprintln!(
        "netfish netted shrimps at the fishing spot 316 with a small fishing net: walked {start:?} -> {:?}, fishing experience {before} -> {after}",
        fish.position()
    );
    fish.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // FishingNPC: a fishing spot moves to a random tile of its area on the
    // first tick its region is active (its switch delay starts at 0) unless
    // an NPC stands there. The Fishing Guild lists 36 tiles for the nine
    // spots it owns, so some spot stands off every spawn tile right away.
    let spawns = [
        [2607, 3416],
        [2604, 3417],
        [2602, 3419],
        [2602, 3411],
        [2605, 3413],
        [2609, 3416],
        [2610, 3413],
        [2605, 3421],
        [2602, 3423],
        [2603, 3426],
        [2612, 3411],
    ];
    let start = [2598, 3418, 0];
    write_save(&players, "traceone", "movespot", start, &[]);
    let (code, guild) = Client::login(address, "movespot").await;
    assert_eq!(code, 2, "movespot's login");
    let mut guild = guild.unwrap();
    guild
        .until(Duration::from_secs(10), "movespot's rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    let moved = |c: &Client| {
        let base = c.base?;
        c.npcs
            .actors
            .values()
            .filter(|n| [326, 333, 334].contains(&n.type_id))
            .map(|n| [base[0] + n.tile[0], base[1] + n.tile[1]])
            .find(|tile| !spawns.contains(tile))
    };
    guild
        .until_pinging(Duration::from_secs(30), "a moved fishing spot", |c| {
            moved(c).is_some()
        })
        .await;
    let tile = moved(&guild).unwrap();
    assert!(
        (2599..=2612).contains(&tile[0]) && (3410..=3426).contains(&tile[1]),
        "the moved spot stands on a Fishing Guild tile: {tile:?}"
    );
    eprintln!("movespot saw a Fishing Guild fishing spot off its spawn tile, at {tile:?}");
    guild.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // Barbarian fishing: SpotManager's five fishing spots (2722) below the
    // Baxtorian Falls, "Use-rod" with a barbarian rod and feathers at
    // Fishing 48, Agility 15 and Strength 15, then the knife on the catch.
    let start = [2505, 3495, 0];
    let inventory = [(0, 11323, 1), (1, 314, 50), (2, 946, 1)];
    write_save_with(
        &players,
        "traceone",
        "barbfish",
        start,
        &inventory,
        |save| {
            for (skill, level, experience) in [
                (10, "48", "83014.0"),
                (16, "15", "2411.0"),
                (2, "15", "2411.0"),
            ] {
                save["skills"][skill]["static"] = Value::String(level.into());
                save["skills"][skill]["dynamic"] = Value::String(level.into());
                save["skills"][skill]["experience"] = Value::String(experience.into());
            }
        },
    );
    let (code, barb) = Client::login(address, "barbfish").await;
    assert_eq!(code, 2, "barbfish's login");
    let mut barb = barb.unwrap();
    barb.until(Duration::from_secs(10), "barbfish's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let spots = |c: &Client| {
        let Some(base) = c.base else {
            return Vec::new();
        };
        c.npcs
            .actors
            .iter()
            .filter(|(_, n)| n.type_id == 2722)
            .map(|(i, n)| (*i as i32, [base[0] + n.tile[0], base[1] + n.tile[1]]))
            .collect::<Vec<_>>()
    };
    barb.until_pinging(
        Duration::from_secs(15),
        "the barbarian fishing spots",
        |c| !spots(c).is_empty(),
    )
    .await;
    let seen = spots(&barb);
    let listed = [
        [2506, 3494],
        [2504, 3497],
        [2500, 3506],
        [2500, 3509],
        [2500, 3512],
        [2504, 3516],
    ];
    assert!(
        seen.iter().all(|(_, tile)| listed.contains(tile)),
        "every barbarian fishing spot stands on a SpotManager location: {seen:?}"
    );
    // The nearest spot.
    let (index, tile) = *seen
        .iter()
        .min_by_key(|(_, t)| (t[0] - start[0]).abs().max((t[1] - start[1]).abs()))
        .unwrap();
    let amount = |c: &Client, id: i32| {
        c.containers
            .get(&93)
            .map(|slots| {
                slots
                    .values()
                    .filter(|(item, _)| *item == id)
                    .map(|(_, n)| *n)
                    .sum::<i32>()
            })
            .unwrap_or(0)
    };
    let from = barb.messages.len();
    let before = [10, 16, 2].map(|skill| barb.skills.get(&skill).map_or(0, |s| s.1));
    barb.send(npc_option1(index)).await;
    barb.until_pinging(Duration::from_secs(30), "the cast", |c| {
        said(c, from, "You attempt to catch a fish.")
    })
    .await;
    assert!(
        said(&barb, from, "You cast out your line..."),
        "barbfish's messages: {:?}",
        &barb.messages[from..]
    );
    // The first pulse only sets the delay; then a roll every five ticks.
    barb.until_pinging(Duration::from_secs(300), "a leaping trout", |c| {
        held(c, 11328) >= 1
    })
    .await;
    assert!(
        said(&barb, from, "You catch a leaping trout."),
        "barbfish's messages: {:?}",
        &barb.messages[from..]
    );
    assert_eq!(amount(&barb, 314), 49, "one feather was used as bait");
    // The catch adds experience to the three skills; this save has not
    // completed the tutorial, so `Skills.addExperience` caps each at 175.
    let after = [10, 16, 2].map(|skill| barb.skills.get(&skill).map_or(0, |s| s.1));
    assert_eq!(
        after,
        [175, 175, 175],
        "fishing, agility and strength experience after the catch (before: {before:?})"
    );
    // KnifeWithFish: FishCuttingPulse replaces the fishing pulse.
    let slot = barb.slot_of(93, 11328).unwrap();
    let trout = held(&barb, 11328);
    let from = barb.messages.len();
    let cooking = barb.skills.get(&7).map_or(0, |s| s.1);
    barb.send(use_item_on_item(946, 2, 11328, slot)).await;
    barb.until_pinging(Duration::from_secs(20), "the cut fish", |c| {
        held(c, 11328) < trout
            && (said(c, from, "usable as bait.")
                || said(c, from, "useless fragments, which you discard.")
                || said(
                    c,
                    from,
                    "You cut open the fish and extract some fish cuts and roe.",
                ))
    })
    .await;
    let roe = amount(&barb, 11324);
    let offcuts = amount(&barb, 11334);
    let cooked = barb.skills.get(&7).map_or(0, |s| s.1);
    assert_eq!(
        roe > 0,
        cooked > cooking,
        "roe comes with cooking experience"
    );
    assert!(offcuts == 0 || roe > 0, "offcuts only come with roe");
    eprintln!(
        "barbfish used the rod on the spot 2722 at {tile:?} from {start:?} (stood at {:?}), caught a leaping trout (experience {before:?} -> {after:?}) and cut it: roe {roe}, offcuts {offcuts}",
        barb.position()
    );
    barb.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // Otto Godblessed (2725): OttoGodblessedDialogue's "talk-to" opens the
    // DialogueLabeller conversation. A save with no barbarian training
    // attribute takes the first-time branch; "You think so?" leads to the
    // training menu, the rod topic sets `barbtraining:rod` to 1, and
    // leaving hands out the Barbarian skills book (11340). The bed (25268)
    // then gives the barbarian rod.
    let start = [2501, 3488, 0];
    write_save(&players, "traceone", "ottotalk", start, &[]);
    let (code, otto) = Client::login(address, "ottotalk").await;
    assert_eq!(code, 2, "ottotalk's login");
    let mut otto = otto.unwrap();
    otto.until(Duration::from_secs(10), "ottotalk's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let ottos = |c: &Client| {
        c.npcs
            .actors
            .iter()
            .find(|(_, n)| n.type_id == 2725)
            .map(|(i, _)| *i as i32)
    };
    otto.until_pinging(Duration::from_secs(15), "Otto Godblessed", |c| {
        ottos(c).is_some()
    })
    .await;
    let index = ottos(&otto).unwrap();
    let picks = [
        "You think so?",
        "Are there any ways to use a fishing rod which I might learn?",
        "I have no more questions at this time.",
    ];
    // The chat interfaces (the player's 64-67, an NPC's 241-244) and the
    // option lists; other texts (the music tab's track name) are not pages.
    let dialogue = |component: i32| {
        let interface = component >> 16;
        (64..=67).contains(&interface) || (224..=244).contains(&interface)
    };
    let mut picked = Vec::new();
    let mut transcript = Vec::new();
    let mut from = otto.texts.len();
    otto.send(npc_option1(index)).await;
    for step in 0..40 {
        otto.until_pinging(Duration::from_secs(20), "Otto's next page", |c| {
            c.texts[from..].iter().any(|(_, p, _)| dialogue(*p))
                || held(c, 11340) >= 1
                || c.messages.iter().any(|(_, m)| m == "I can't reach that.")
        })
        .await;
        assert!(
            !otto
                .messages
                .iter()
                .any(|(_, m)| m == "I can't reach that."),
            "ottotalk could not reach Otto from {:?}",
            otto.position()
        );
        if !otto.texts[from..].iter().any(|(_, p, _)| dialogue(*p)) {
            break;
        }
        // The rest of the page's texts.
        otto.pump(Duration::from_millis(300)).await;
        let page: Vec<(i32, String)> = otto.texts[from..]
            .iter()
            .filter(|(_, p, _)| dialogue(*p))
            .map(|(_, p, t)| (*p, t.clone()))
            .collect();
        from = otto.texts.len();
        let interface = page.last().unwrap().0 >> 16;
        let chat = (64..=67).contains(&interface) || (241..=244).contains(&interface);
        let line = format!(
            "{interface}: {}",
            page.iter()
                .map(|(_, t)| t.as_str())
                .collect::<Vec<_>>()
                .join(" | ")
        );
        if std::env::var_os("RS09_LIVE_VERBOSE").is_some() {
            eprintln!("ottotalk step {step}: {line}");
        }
        transcript.push(line);
        if chat {
            // An NPC's or the player's lines: Continue is the child after
            // the lines.
            let lines = if interface >= 241 {
                interface - 241
            } else {
                interface - 64
            };
            otto.send(continue_option(interface, lines + 5)).await;
        } else {
            let (component, text) = page
                .iter()
                .find(|(_, t)| picks.contains(&t.as_str()))
                .unwrap_or_else(|| panic!("step {step}: no option to pick in {page:?}"));
            picked.push(text.clone());
            otto.send(continue_option(component >> 16, component & 0xffff))
                .await;
        }
    }
    eprintln!("ottotalk's conversation: {transcript:#?}");
    assert_eq!(picked, picks, "the options chosen: {transcript:#?}");
    assert!(
        transcript
            .iter()
            .any(|page| page.contains("Take the rod from under the bed in my")),
        "Otto taught the rod: {transcript:#?}"
    );
    assert_eq!(held(&otto, 11340), 1, "the Barbarian skills book");
    assert_eq!(held(&otto, 11323), 0, "no rod before the bed");
    let from = otto.messages.len();
    otto.send(scenery_option1(25268, OTTO_BED[0], OTTO_BED[1]))
        .await;
    otto.until_pinging(Duration::from_secs(20), "the rod from the bed", |c| {
        held(c, 11323) >= 1
    })
    .await;
    assert!(
        said(
            &otto,
            from,
            "You find a heavy fishing rod under the bed and take it."
        ),
        "ottotalk's messages: {:?}",
        &otto.messages[from..]
    );
    eprintln!(
        "ottotalk learned barbarian fishing from Otto in {} pages, took the book and found the rod under the bed",
        transcript.len()
    );
    otto.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // Firemaking: a tinderbox used with logs. The log goes to the ground,
    // FireMakingPulse rolls every third tick (at level 1 normal logs always
    // light), the fire replaces the log, the player steps off it and gains
    // 40 experience; the fire burns 180 ticks and leaves ashes.
    let start = [3226, 3146, 0];
    let inventory = [(0, 590, 1), (1, 1511, 1), (2, 1511, 1)];
    write_save(&players, "traceone", "firelog", start, &inventory);
    let (code, fire) = Client::login(address, "firelog").await;
    assert_eq!(code, 2, "firelog's login");
    let mut fire = fire.unwrap();
    fire.until(Duration::from_secs(10), "firelog's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let from = fire.messages.len();
    fire.send(use_item_on_item(590, 0, 1511, 1)).await;
    fire.until_pinging(Duration::from_secs(20), "the log on the ground", |c| {
        said(c, from, "You attempt to light the logs..")
    })
    .await;
    assert_eq!(held(&fire, 1511), 1, "one log left the inventory");
    fire.until_pinging(Duration::from_secs(30), "the fire", |c| {
        said(c, from, "The fire catches and the logs begin to burn.")
            && c.skills.get(&11).is_some_and(|s| s.1 == 40)
    })
    .await;
    fire.until_pinging(Duration::from_secs(10), "the step off the fire", |c| {
        c.position() != start
    })
    .await;
    let stood = fire.position();
    assert_eq!(
        (stood[0] - start[0]).abs() + (stood[1] - start[1]).abs(),
        1,
        "firelog stepped one tile off the fire: {stood:?}"
    );
    assert!(
        !fire.ground_ids(start).contains(&1511),
        "the log on the ground was burnt"
    );
    // Fires cannot be stacked: the fire is an object on its tile. The
    // second log is lit from the new tile at once (`last-firemake`) or on a
    // later roll.
    let from = fire.messages.len();
    fire.send(use_item_on_item(590, 0, 1511, 2)).await;
    fire.until_pinging(Duration::from_secs(30), "the second fire", |c| {
        said(c, from, "The fire catches and the logs begin to burn.")
            && c.skills.get(&11).is_some_and(|s| s.1 == 80)
    })
    .await;
    assert_eq!(held(&fire, 1511), 0, "both logs were burnt");
    // 180 ticks later the first fire goes out and leaves its ashes.
    fire.until_pinging(Duration::from_secs(150), "the ashes", |c| {
        c.ground_ids(start).contains(&592)
    })
    .await;
    eprintln!(
        "firelog lit two logs with a tinderbox from {start:?} (stepped to {stood:?}), firemaking experience 80, and the first fire left ashes"
    );
    fire.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // BoneBuryListener: the bones' "Bury" option digs at once and the
    // STRONG script a tick later empties the slot and rewards prayer
    // experience (4.5 for bones, 15 for big bones). The SKILLING clock
    // holds a second click for two ticks.
    let inventory = [(0, 526, 1), (1, 526, 1), (2, 532, 1)];
    write_save(&players, "traceone", "burybones", start, &inventory);
    let (code, bury) = Client::login(address, "burybones").await;
    assert_eq!(code, 2, "burybones' login");
    let mut bury = bury.unwrap();
    bury.until(Duration::from_secs(10), "burybones' rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let from = bury.messages.len();
    let count = |c: &Client, from: usize, line: &str| {
        c.messages[from..].iter().filter(|(_, m)| m == line).count()
    };
    // Two clicks in one tick: the second finds the clock set and is dropped.
    bury.send(item_option1(526, 0)).await;
    bury.send(item_option1(526, 1)).await;
    bury.until_pinging(Duration::from_secs(20), "the first bones buried", |c| {
        said(c, from, "You bury the bones.") && c.skills.get(&5).is_some_and(|s| s.1 == 4)
    })
    .await;
    tokio::time::sleep(Duration::from_secs(3)).await;
    bury.until_pinging(Duration::from_secs(5), "burybones' quiet", |_| true)
        .await;
    assert_eq!(
        (held(&bury, 526), held(&bury, 532)),
        (1, 1),
        "one click buried one set of bones"
    );
    assert_eq!(
        count(&bury, from, "You dig a hole in the ground."),
        1,
        "the second click waited for the skilling clock"
    );
    for (id, slot, experience) in [(526, 1, 9), (532, 2, 24)] {
        let from = bury.messages.len();
        bury.send(item_option1(id, slot)).await;
        bury.until_pinging(Duration::from_secs(20), "more bones buried", |c| {
            said(c, from, "You dig a hole in the ground.")
                && said(c, from, "You bury the bones.")
                && c.skills.get(&5).is_some_and(|s| s.1 == experience)
        })
        .await;
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
    assert_eq!(
        (held(&bury, 526), held(&bury, 532)),
        (0, 0),
        "every set of bones was buried"
    );
    assert_eq!(bury.position(), start, "burying does not move the player");
    eprintln!("burybones buried two bones and big bones at {start:?}, prayer experience 24");
    bury.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // PrayerAltarListener: Lumbridge church's altar 36972 recharges a drained
    // player (level 43, 3 points left), and says so when the points are full.
    let church = [ALTAR_STAND[0], ALTAR_STAND[1], 0];
    write_save_with(&players, "traceone", "prayaltar", church, &[], |save| {
        save["skills"][5]["static"] = Value::String("43".into());
        save["skills"][5]["dynamic"] = Value::String("43".into());
        save["skills"][5]["experience"] = Value::String("51000.0".into());
        save["skills"][5]["prayerPoints"] = Value::String("3.0".into());
    });
    let (code, pray) = Client::login(address, "prayaltar").await;
    assert_eq!(code, 2, "prayaltar's login");
    let mut pray = pray.unwrap();
    pray.until(Duration::from_secs(10), "prayaltar's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    assert_eq!(
        pray.skills.get(&5).map(|s| s.0),
        Some(3),
        "prayaltar starts with three prayer points"
    );
    let from = pray.messages.len();
    pray.send(scenery_option1(36972, ALTAR[0], ALTAR[1])).await;
    pray.until_pinging(Duration::from_secs(30), "the recharge", |c| {
        said(c, from, "You recharge your prayer points.")
            && c.skills.get(&5).is_some_and(|s| s.0 == 43)
    })
    .await;
    // The lock of three ticks runs out, then the altar has nothing to give.
    tokio::time::sleep(Duration::from_secs(3)).await;
    let from = pray.messages.len();
    pray.send(scenery_option1(36972, ALTAR[0], ALTAR[1])).await;
    pray.until_pinging(Duration::from_secs(30), "the full points", |c| {
        said(c, from, "You already have full prayer points.")
    })
    .await;
    assert!(
        !said(&pray, from, "You recharge your prayer points."),
        "a full player is not recharged"
    );
    eprintln!("prayaltar recharged 3 to 43 prayer points at the altar 36972 at {ALTAR:?}");
    pray.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // The chaos altar's "check" (61, Varrock's Zamorak temple): a player who
    // is not at Merlin's Crystal's stage 70 reads what the altar is.
    write_save(&players, "traceone", "praycheck", [3260, 3383, 0], &[]);
    let mut check = enter(address, "praycheck").await;
    let from = check.messages.len();
    check.send(scenery_option2(61, 3259, 3381)).await;
    check
        .until_pinging(Duration::from_secs(30), "the altar's check", |c| {
            said(c, from, "An altar of the evil god Zamorak.")
        })
        .await;
    assert!(
        !said(&check, from, "prayer points"),
        "the check is not the altar's prayer"
    );
    eprintln!("praycheck: the chaos altar 61's check names the altar");
    check.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // LogCraftableListeners: a knife on logs opens the four-option make-X
    // dialogue (305). A shortbow needs level 5 and is refused with a
    // dialogue; "Make 10" arrow shafts cuts the three logs, one every three
    // ticks, 15 shafts and 5 experience each.
    let inventory = [(0, 946, 1), (1, 1511, 1), (2, 1511, 1), (3, 1511, 1)];
    write_save(&players, "traceone", "fletchlog", start, &inventory);
    let (code, fletch) = Client::login(address, "fletchlog").await;
    assert_eq!(code, 2, "fletchlog's login");
    let mut fletch = fletch.unwrap();
    fletch
        .until(Duration::from_secs(10), "fletchlog's rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    let shown = |c: &Client, from: usize, pointer: i32, what: &str| {
        c.texts[from..]
            .iter()
            .any(|(_, at, t)| *at == pointer && t.contains(what))
    };
    let read = |c: &Client, from: usize, what: &str| {
        c.texts[from..].iter().any(|(_, _, t)| t.contains(what))
    };
    let texts = fletch.texts.len();
    fletch.send(use_item_on_item(946, 0, 1511, 1)).await;
    fletch
        .until_pinging(Duration::from_secs(20), "the make-X dialogue", |c| {
            shown(c, texts, (305 << 16) | 9, "Arrow shaft")
                && shown(c, texts, (305 << 16) | 13, "Shortbow")
                && shown(c, texts, (305 << 16) | 17, "Longbow")
                && shown(c, texts, (305 << 16) | 21, "Wooden stock")
        })
        .await;
    // "Make 1" of the second item (the interpreter hands its plugin the
    // component less one).
    let texts = fletch.texts.len();
    fletch.send(continue_option(305, 13)).await;
    fletch
        .until_pinging(Duration::from_secs(20), "the level refusal", |c| {
            read(c, texts, "You need a Fletching skill of 5 or above to")
        })
        .await;
    assert_eq!(held(&fletch, 1511), 3, "no log was cut for the shortbow");
    // "Make 10" of the first item.
    let texts = fletch.texts.len();
    let from = fletch.messages.len();
    fletch.send(use_item_on_item(946, 0, 1511, 1)).await;
    fletch
        .until_pinging(Duration::from_secs(20), "the second make-X dialogue", |c| {
            shown(c, texts, (305 << 16) | 9, "Arrow shaft")
        })
        .await;
    fletch.send(continue_option(305, 7)).await;
    fletch
        .until_pinging(Duration::from_secs(40), "the three logs cut", |c| {
            held(c, 1511) == 0 && c.skills.get(&9).is_some_and(|s| s.1 == 15)
        })
        .await;
    let cuts = fletch.messages[from..]
        .iter()
        .filter(|(_, m)| m == "You carefully cut the wood into 15 arrow shafts.")
        .count();
    assert_eq!(cuts, 3, "one message a log");
    let shafts = fletch.containers[&93]
        .values()
        .find(|(item, _)| *item == 52)
        .map(|(_, amount)| *amount);
    assert_eq!(shafts, Some(45), "the shafts stack");
    eprintln!("fletchlog cut three logs into 45 arrow shafts, fletching experience 15");
    fletch.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // StringingListeners and ArrowListeners: the wrong string is refused
    // with a message; a bow string on a shortbow (u) opens the one-option
    // dialogue (309) and "Make 1" strings it; a shaft on feathers opens the
    // make-sets dialogue (582) and one set is 15 headless arrows; five sets
    // of bronze arrows stop after the first when the headless arrows run
    // out.
    let inventory = [
        (0, 50, 1),
        (1, 1777, 1),
        (2, 9438, 1),
        (3, 52, 20),
        (4, 314, 20),
        (5, 39, 20),
    ];
    write_save_with(
        &players,
        "traceone",
        "fletcharrow",
        start,
        &inventory,
        |save| {
            save["skills"][9]["static"] = Value::String("5".into());
            save["skills"][9]["dynamic"] = Value::String("5".into());
        },
    );
    let (code, arrow) = Client::login(address, "fletcharrow").await;
    assert_eq!(code, 2, "fletcharrow's login");
    let mut arrow = arrow.unwrap();
    arrow
        .until(Duration::from_secs(10), "fletcharrow's rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    let amount = |c: &Client, id: i32| {
        c.containers
            .get(&93)
            .and_then(|slots| slots.values().find(|(item, _)| *item == id))
            .map(|(_, amount)| *amount)
            .unwrap_or(0)
    };
    let from = arrow.messages.len();
    arrow.send(use_item_on_item(9438, 2, 50, 0)).await;
    arrow
        .until_pinging(Duration::from_secs(20), "the wrong string", |c| {
            said(c, from, "That's not the right kind of string for this.")
        })
        .await;
    let texts = arrow.texts.len();
    arrow.send(use_item_on_item(1777, 1, 50, 0)).await;
    arrow
        .until_pinging(Duration::from_secs(20), "the stringing dialogue", |c| {
            shown(c, texts, (309 << 16) | 6, "Shortbow")
        })
        .await;
    arrow.send(continue_option(309, 6)).await;
    arrow
        .until_pinging(Duration::from_secs(20), "the strung shortbow", |c| {
            amount(c, 841) == 1 && said(c, from, "You add a string to the bow.")
        })
        .await;
    assert_eq!(
        (amount(&arrow, 50), amount(&arrow, 1777)),
        (0, 0),
        "the bow and the string are used"
    );
    let texts = arrow.texts.len();
    arrow.send(use_item_on_item(52, 3, 314, 4)).await;
    arrow
        .until_pinging(Duration::from_secs(20), "the headless dialogue", |c| {
            shown(c, texts, (582 << 16) | 5, "Headless arrow")
        })
        .await;
    arrow.send(continue_option(582, 6)).await;
    arrow
        .until_pinging(Duration::from_secs(20), "one set of headless arrows", |c| {
            amount(c, 53) == 15 && said(c, from, "You attach feathers to 15 arrow shafts.")
        })
        .await;
    assert_eq!(
        (amount(&arrow, 52), amount(&arrow, 314)),
        (5, 5),
        "one set takes 15 shafts and 15 feathers"
    );
    let texts = arrow.texts.len();
    let slot = arrow.containers[&93]
        .iter()
        .find(|(_, (item, _))| *item == 53)
        .map(|(slot, _)| *slot)
        .expect("the headless arrows' slot");
    arrow.send(use_item_on_item(53, slot, 39, 5)).await;
    arrow
        .until_pinging(Duration::from_secs(20), "the arrow dialogue", |c| {
            shown(c, texts, (582 << 16) | 5, "Bronze arrow")
        })
        .await;
    // Five sets: the second finds no headless arrow and stops.
    arrow.send(continue_option(582, 4)).await;
    arrow
        .until_pinging(Duration::from_secs(30), "the bronze arrows", |c| {
            amount(c, 882) == 15 && said(c, from, "You attach arrow heads to 15 arrow shafts.")
        })
        .await;
    arrow.pump(Duration::from_secs(4)).await;
    assert_eq!(
        (amount(&arrow, 882), amount(&arrow, 53), amount(&arrow, 39)),
        (15, 0, 5),
        "one set of bronze arrows"
    );
    // 5 for the bow, 15 for the headless arrows, 19.5 for the tips.
    let experience = arrow.skills.get(&9).map(|s| s.1);
    assert!(
        matches!(experience, Some(39 | 40)),
        "fletcharrow's experience: {experience:?}"
    );
    eprintln!("fletcharrow strung a shortbow and made 15 headless then 15 bronze arrows");
    arrow.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // Bolt, Dart, Limbing and GemBolt listeners: feathers on unfinished
    // bolts make one set of ten; darts are refused without Tourist Trap;
    // the wrong limbs are refused with a message and the right ones make
    // the crossbow; a chisel cuts an opal into twelve tips, and the tips on
    // the bolts make ten opal bolts.
    let inventory = [
        (0, 314, 20),
        (1, 9375, 20),
        (2, 819, 5),
        (3, 9440, 1),
        (4, 9420, 1),
        (5, 9422, 1),
        (6, 1755, 1),
        (7, 1609, 1),
    ];
    write_save_with(
        &players,
        "traceone",
        "fletchbolt",
        start,
        &inventory,
        |save| {
            save["skills"][9]["static"] = Value::String("11".into());
            save["skills"][9]["dynamic"] = Value::String("11".into());
        },
    );
    let (code, bolt) = Client::login(address, "fletchbolt").await;
    assert_eq!(code, 2, "fletchbolt's login");
    let mut bolt = bolt.unwrap();
    bolt.until(Duration::from_secs(10), "fletchbolt's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let from = bolt.messages.len();
    let texts = bolt.texts.len();
    bolt.send(use_item_on_item(314, 0, 9375, 1)).await;
    bolt.until_pinging(Duration::from_secs(20), "the bolt dialogue", |c| {
        shown(c, texts, (582 << 16) | 5, "Bronze bolts")
    })
    .await;
    bolt.send(continue_option(582, 6)).await;
    bolt.until_pinging(Duration::from_secs(20), "one set of bolts", |c| {
        amount(c, 877) == 10 && said(c, from, "You fletch 10 bolts")
    })
    .await;
    assert_eq!(
        (amount(&bolt, 314), amount(&bolt, 9375)),
        (10, 10),
        "one set takes ten feathers and ten unfinished bolts"
    );
    let texts = bolt.texts.len();
    bolt.send(use_item_on_item(314, 0, 819, 2)).await;
    bolt.until_pinging(Duration::from_secs(20), "the dart dialogue", |c| {
        shown(c, texts, (582 << 16) | 5, "Bronze dart")
    })
    .await;
    let texts = bolt.texts.len();
    bolt.send(continue_option(582, 6)).await;
    bolt.until_pinging(Duration::from_secs(20), "the Tourist Trap refusal", |c| {
        read(c, texts, "You need to have completed Tourist Trap")
    })
    .await;
    assert_eq!(
        (amount(&bolt, 806), amount(&bolt, 819)),
        (0, 5),
        "no dart is made without the quest"
    );
    bolt.send(use_item_on_item(9422, 5, 9440, 3)).await;
    bolt.until_pinging(Duration::from_secs(20), "the wrong limbs", |c| {
        said(
            c,
            from,
            "That's not the right limb to attach to that stock.",
        )
    })
    .await;
    let texts = bolt.texts.len();
    bolt.send(use_item_on_item(9420, 4, 9440, 3)).await;
    bolt.until_pinging(Duration::from_secs(20), "the limbing dialogue", |c| {
        shown(c, texts, (309 << 16) | 6, "Bronze c'bow (u)")
    })
    .await;
    bolt.send(continue_option(309, 6)).await;
    bolt.until_pinging(Duration::from_secs(20), "the unstrung crossbow", |c| {
        amount(c, 9454) == 1 && said(c, from, "You attach the metal limbs to the stock.")
    })
    .await;
    assert_eq!(
        (
            amount(&bolt, 9440),
            amount(&bolt, 9420),
            amount(&bolt, 9422)
        ),
        (0, 0, 1),
        "the stock and its limbs are used"
    );
    let texts = bolt.texts.len();
    bolt.send(use_item_on_item(1755, 6, 1609, 7)).await;
    bolt.until_pinging(Duration::from_secs(20), "the gem dialogue", |c| {
        shown(c, texts, (309 << 16) | 6, "Opal")
    })
    .await;
    bolt.send(continue_option(309, 6)).await;
    bolt.until_pinging(Duration::from_secs(30), "the opal bolt tips", |c| {
        amount(c, 45) == 12 && amount(c, 1609) == 0
    })
    .await;
    // The crafting loop's delay runs out before the next script is taken.
    bolt.pump(Duration::from_secs(5)).await;
    let texts = bolt.texts.len();
    let slot = |id: i32| bolt.slot_of(93, id).expect("the item is held");
    let (bolts, tips) = (slot(877), slot(45));
    bolt.send(use_item_on_item(877, bolts, 45, tips)).await;
    bolt.until_pinging(Duration::from_secs(20), "the tipping dialogue", |c| {
        shown(c, texts, (582 << 16) | 5, "Opal bolts")
    })
    .await;
    // Ten sets: the second finds no bronze bolt and stops.
    bolt.send(continue_option(582, 3)).await;
    bolt.until_pinging(Duration::from_secs(30), "the opal bolts", |c| {
        amount(c, 879) == 10 && said(c, from, "You fletch 10 bolts.")
    })
    .await;
    bolt.pump(Duration::from_secs(4)).await;
    assert_eq!(
        (amount(&bolt, 879), amount(&bolt, 877), amount(&bolt, 45)),
        (10, 0, 2),
        "one set of opal bolts"
    );
    // 5 for the bolts, 12 for the crossbow, 1.6 for the gem, 16 for the tips.
    let experience = bolt.skills.get(&9).map(|s| s.1);
    assert!(
        matches!(experience, Some(34 | 35)),
        "fletchbolt's experience: {experience:?}"
    );
    eprintln!(
        "fletchbolt made 10 bronze bolts, a bronze crossbow (u), 12 opal tips and 10 opal bolts"
    );
    bolt.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // ZogreFletchingListeners: at Zogre Flesh Eaters' stage 7 (quest index
    // 40, read through the quest framework) the comp ogre bow is refused
    // (it needs 8), and bronze nails on flighted ogre arrows open the
    // ONE_OPTION dialogue (309); "Make 1" runs one task pulse, which makes
    // six bronze brutal arrows.
    let inventory = [(0, 4827, 1), (1, 4819, 12), (2, 2865, 12)];
    write_save_with(
        &players,
        "traceone",
        "fletchzogre",
        start,
        &inventory,
        |save| {
            for skill in [4, 9] {
                save["skills"][skill]["static"] = Value::String("99".into());
                save["skills"][skill]["dynamic"] = Value::String("99".into());
            }
            save["quests"]["questStages"] =
                serde_json::json!([{"questId": "40", "questStage": "7"}]);
        },
    );
    let (code, zogre) = Client::login(address, "fletchzogre").await;
    assert_eq!(code, 2, "fletchzogre's login");
    let mut zogre = zogre.unwrap();
    zogre
        .until(Duration::from_secs(10), "fletchzogre's rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    let from = zogre.messages.len();
    zogre.send(item_option2(4827, 0)).await;
    zogre
        .until_pinging(Duration::from_secs(20), "the bow refused", |c| {
            said(
                c,
                from,
                "You need to complete part of Zogre Flesh Eaters to equip this.",
            )
        })
        .await;
    assert_eq!(
        amount(&zogre, 4827),
        1,
        "the comp ogre bow stays in the inventory"
    );
    let opened = zogre.opened.len();
    zogre.send(use_item_on_item(4819, 1, 2865, 2)).await;
    zogre
        .until_pinging(Duration::from_secs(20), "the brutal arrow dialogue", |c| {
            c.opened[opened..].iter().any(|(_, id)| *id == 309)
        })
        .await;
    zogre.send(continue_option(309, 6)).await;
    zogre
        .until_pinging(Duration::from_secs(20), "the brutal arrows", |c| {
            amount(c, 4773) == 6 && said(c, from, "You make 6 brutal arrows.")
        })
        .await;
    zogre.pump(Duration::from_secs(3)).await;
    assert_eq!(
        (
            amount(&zogre, 4773),
            amount(&zogre, 4819),
            amount(&zogre, 2865)
        ),
        (6, 6, 6),
        "one task pulse: six of each"
    );
    eprintln!("fletchzogre: comp ogre bow refused at stage 7, 6 bronze brutal arrows made");
    zogre.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // ThievingListeners: a man's "Pickpocket" option. A success gives the
    // MAN table's three coins and 8 experience; a failure stuns the player
    // and hits for 1. The chance at level 1 is 181/256, so the attempts
    // are repeated until one succeeds. The man is the one who spawns in
    // the castle courtyard (3222,3221); others in view stand behind walls.
    let start = [3222, 3223, 0];
    write_save(&players, "traceone", "pickman", start, &[]);
    let (code, thief) = Client::login(address, "pickman").await;
    assert_eq!(code, 2, "pickman's login");
    let mut thief = thief.unwrap();
    thief
        .until(Duration::from_secs(10), "pickman's rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    let man = |c: &Client| {
        let base = c.base?;
        c.npcs
            .actors
            .iter()
            .filter(|(_, n)| (1..=3).contains(&n.type_id))
            .min_by_key(|(_, n)| {
                let (dx, dy) = (base[0] + n.tile[0] - 3222, base[1] + n.tile[1] - 3221);
                dx.abs().max(dy.abs())
            })
            .map(|(i, _)| *i as i32)
    };
    thief
        .until_pinging(Duration::from_secs(15), "a man in view", |c| {
            man(c).is_some()
        })
        .await;
    // A click is repeated when nothing comes of it within twelve seconds:
    // the man wanders, and a walk towards him can end short of him or at a
    // wall ("I can't reach that.").
    let (mut successes, mut failures, mut unanswered) = (0, 0, 0);
    for _ in 0..16 {
        let from = thief.messages.len();
        let coins = amount(&thief, 995);
        let index = man(&thief).expect("a man is still in view");
        thief.send(npc_option3(index)).await;
        let mut stunned = false;
        for _ in 0..12 {
            thief.pump(Duration::from_secs(1)).await;
            stunned = said(&thief, from, "You have been stunned!");
            if stunned || amount(&thief, 995) > coins {
                break;
            }
        }
        if amount(&thief, 995) > coins {
            successes += 1;
            assert_eq!(amount(&thief, 995), coins + 3, "a man's three coins");
            break;
        }
        if stunned {
            failures += 1;
            // The stun's five ticks.
            thief.pump(Duration::from_secs(4)).await;
        } else {
            unanswered += 1;
        }
    }
    assert_eq!(successes, 1, "pickman never succeeded in sixteen clicks");
    thief.pump(Duration::from_secs(2)).await;
    let experience = thief.skills.get(&17).map(|s| s.1);
    assert_eq!(experience, Some(8), "pickman's thieving experience");
    eprintln!(
        "pickman stole 3 coins from a man after {failures} failed attempts and {unanswered} unanswered clicks"
    );
    thief.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
    stall_part(address, &players).await;
    chest_part(address, &players).await;
    door_part(address, &players).await;
    zone_door_part(address, &players).await;
    pick_part(address, &players).await;
    herb_part(address, &players).await;
    grind_part(address, &players).await;
    gem_part(address, &players).await;
    wares_part(address, &players).await;
    stations_part(address, &players).await;
    jewellery_part(address, &players).await;
    leather_part(address, &players).await;
    pottery_part(address, &players).await;
    weaving_part(address, &players).await;
    armour_part(address, &players).await;
    lights_part(address, &players).await;
    agility_part(address, &players).await;
    barbarian_part(address, &players).await;
    shortcuts_part(address, &players).await;
    agility_more_parts(address, &players).await;
}

/// The chest part of the gather scenario: ThievableChestPlugin on the
/// ten-coin chest 2566 in East Ardougne. "Search for traps" at Thieving 40
/// disarms and opens it over six ticks for 10 coins and 7.8 experience;
/// the constant then respawns for eleven ticks, during which "Open" says
/// it has been looted, and after which "Open" springs the trap.
async fn chest_part(address: std::net::SocketAddr, players: &std::path::Path) {
    let said =
        |c: &Client, from: usize, line: &str| c.messages[from..].iter().any(|(_, m)| m == line);
    let amount = |c: &Client, id: i32| -> i32 {
        c.containers
            .get(&93)
            .map(|slots| {
                slots
                    .values()
                    .filter(|(item, _)| *item == id)
                    .map(|(_, n)| *n)
                    .sum()
            })
            .unwrap_or(0)
    };
    let chest = [2676, 3310];
    let start = [chest[0] - 1, chest[1], 0];
    write_save_with(players, "traceone", "chestman", start, &[], |save| {
        // The experience stays 0: this character has not finished the
        // tutorial, which caps a skill's experience at 175.
        save["skills"][17]["static"] = Value::String("40".into());
        save["skills"][17]["dynamic"] = Value::String("40".into());
    });
    let (code, thief) = Client::login(address, "chestman").await;
    assert_eq!(code, 2, "chestman's login");
    let mut thief = thief.unwrap();
    thief
        .until(Duration::from_secs(10), "chestman's rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    let from = thief.messages.len();
    thief.send(scenery_option2(2566, chest[0], chest[1])).await;
    thief
        .until_pinging(Duration::from_secs(15), "the trap found", |c| {
            said(c, from, "You find a trap on the chest...")
        })
        .await;
    thief
        .until_pinging(Duration::from_secs(10), "the treasure", |c| {
            said(c, from, "You find treasure inside!") && amount(c, 995) == 10
        })
        .await;
    assert!(said(&thief, from, "You disable the trap."));
    assert!(said(&thief, from, "You open the chest."));
    thief.pump(Duration::from_secs(1)).await;
    let experience = thief.skills.get(&17).map(|s| s.1);
    assert_eq!(experience, Some(7), "chestman's thieving experience");
    // The chest is the looted id for three ticks, then itself again while
    // the constant still respawns.
    thief.pump(Duration::from_secs(2)).await;
    let from = thief.messages.len();
    thief.send(scenery_option1(2566, chest[0], chest[1])).await;
    thief
        .until_pinging(Duration::from_secs(5), "the looted chest", |c| {
            said(c, from, "It looks like this chest has already been looted.")
        })
        .await;
    // Eleven ticks after the treasure the trap is set again.
    thief.pump(Duration::from_secs(5)).await;
    let from = thief.messages.len();
    thief.send(scenery_option1(2566, chest[0], chest[1])).await;
    thief
        .until_pinging(Duration::from_secs(5), "the sprung trap", |c| {
            said(c, from, "You have activated a trap on the chest.")
        })
        .await;
    assert_eq!(
        amount(&thief, 995),
        10,
        "an opened chest hands over nothing"
    );
    eprintln!(
        "chestman searched the ten-coin chest for traps, found it looted, then sprang its trap"
    );
    thief.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The door part of the gather scenario.
async fn door_part(address: std::net::SocketAddr, players: &std::path::Path) {
    // DoorManagingPlugin and DoorActionHandler: a closed door of a
    // Lumbridge house (36846, on the west edge of its tile) is opened,
    // walked through, closed from inside and opened again.
    let door = [3234, 3207];
    let open = [door[0] - 1, door[1]];
    let start = [door[0] - 2, door[1], 0];
    write_save(players, "traceone", "doorman", start, &[]);
    let (code, walker) = Client::login(address, "doorman").await;
    assert_eq!(code, 2, "doorman's login");
    let mut walker = walker.unwrap();
    walker
        .until(Duration::from_secs(10), "doorman's rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    // The closed door is a wall: a walk to the tile behind it ends outside.
    walker
        .send(actions::worldspace_walk(door[0] + 1, door[1], false))
        .await;
    walker.pump(Duration::from_secs(5)).await;
    let outside = walker.position();
    eprintln!("doorman stands at {outside:?} with the door closed");
    assert!(outside[0] < door[0], "doorman walked through a closed door");
    walker.send(scenery_option1(36846, door[0], door[1])).await;
    walker.pump(Duration::from_secs(4)).await;
    walker
        .send(actions::worldspace_walk(door[0] + 1, door[1], false))
        .await;
    walker
        .until_pinging(
            Duration::from_secs(10),
            "the walk through the open door",
            |c| c.position() == [door[0] + 1, door[1], 0],
        )
        .await;
    // "Close" on the open door (36848, swung onto the tile outside).
    walker.send(scenery_option1(36848, open[0], open[1])).await;
    walker.pump(Duration::from_secs(4)).await;
    // The house has a second, open door on its south side: with this one
    // closed the two tiles to the tile outside are a walk around the
    // house, which four ticks do not finish.
    walker
        .send(actions::worldspace_walk(open[0], open[1], false))
        .await;
    walker.pump(Duration::from_millis(2400)).await;
    let detour = walker.position();
    eprintln!("doorman is at {detour:?} four ticks after the door closed again");
    assert_ne!(
        detour,
        [open[0], open[1], 0],
        "the closed door did not block"
    );
    walker
        .send(actions::worldspace_walk(door[0] + 1, door[1], false))
        .await;
    walker
        .until_pinging(Duration::from_secs(15), "the walk back inside", |c| {
            c.position() == [door[0] + 1, door[1], 0]
        })
        .await;
    walker.send(scenery_option1(36846, door[0], door[1])).await;
    walker.pump(Duration::from_secs(4)).await;
    walker
        .send(actions::worldspace_walk(start[0], start[1], false))
        .await;
    walker
        .until_pinging(Duration::from_millis(2500), "the walk back out", |c| {
            c.position() == start
        })
        .await;
    eprintln!("doorman opened a Lumbridge door, walked in, closed it, opened it and walked out");
    walker.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The zone part of the gather scenario: ZoneMonitor.interact before a
/// scenery option (super::content_zones).
///
/// - The Port Phasmatys bar's trapdoor (7434 at 3681, 3498) is inside
///   PhasmatysZone, whose interact swaps it for the open trapdoor 7435 on
///   "Open" and back on "Close" and then answers false, so
///   DoorManagingPlugin's trapdoor branch still runs after it: "This
///   doesn't seem to go anywhere." both times, with the scene updates.
/// - The trapdoor 5267 (3653, 3519) is one PhasmatysZone takes and this
///   world does not run: refused on the legacy path, so the player faces it
///   (the arrival ran) and gets no message and no movement, where
///   DoorManagingPlugin alone would have answered.
/// - The mining camp's mithril rock (19012 at 3318, 9463) is inside
///   MiningCampZone, which acts only on "Equip"/"Wear": "Prospect" passes
///   the zone check on the listener path and ProspectListener runs. No
///   listener this world installs is on a scenery a zone refuses, so the
///   listener path's refusal is checked by tests/zone_claims.rs only.
async fn zone_door_part(address: std::net::SocketAddr, players: &std::path::Path) {
    let said =
        |c: &Client, from: usize, line: &str| c.messages[from..].iter().any(|(_, m)| m == line);
    // A LocDel of the trapdoor's shape (22) at the tile, then the LocAdd of
    // `id` there.
    let swapped = |c: &Client, from: usize, at: [i32; 2], id: i32| {
        let mut seen = c
            .locs
            .iter()
            .filter(|l| l.0 >= from && l.2 == at && l.3 == 22);
        seen.position(|l| !l.1).is_some() && seen.any(|l| l.1 && l.4 == id)
    };
    const NOWHERE: &str = "This doesn't seem to go anywhere.";

    // The bar trapdoor, from the tile south of it (the tile east of it is
    // behind the bar).
    let trapdoor = [3681, 3498];
    let start = [trapdoor[0], trapdoor[1] - 1, 0];
    write_save(players, "traceone", "phasman", start, &[]);
    let (code, client) = Client::login(address, "phasman").await;
    assert_eq!(code, 2, "phasman's login");
    let mut client = client.unwrap();
    client
        .until(Duration::from_secs(10), "phasman's rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    assert!(
        !client
            .locs
            .iter()
            .any(|&(_, add, tile, _, id)| add && tile == trapdoor && id == 7435),
        "the bar trapdoor is open before anyone opened it"
    );
    // "Open" (the first option) on the closed trapdoor: the scene gets 7435.
    let from = client.messages.len();
    let frames = client.frames.len();
    client
        .send(scenery_option1(7434, trapdoor[0], trapdoor[1]))
        .await;
    client
        .until_pinging(Duration::from_secs(10), "the opened trapdoor", |c| {
            said(c, from, NOWHERE) && swapped(c, frames, trapdoor, 7435)
        })
        .await;
    // "Close" (its second option) on 7435 at the same tile: 7434 is back.
    let from = client.messages.len();
    let frames = client.frames.len();
    client
        .send(scenery_option2(7435, trapdoor[0], trapdoor[1]))
        .await;
    client
        .until_pinging(Duration::from_secs(10), "the closed trapdoor", |c| {
            said(c, from, NOWHERE) && swapped(c, frames, trapdoor, 7434)
        })
        .await;
    assert_eq!(
        client.position(),
        start,
        "the trapdoor took phasman nowhere"
    );
    eprintln!(
        "phasman opened and closed the Port Phasmatys bar trapdoor through PhasmatysZone: {:?}",
        client
            .locs
            .iter()
            .filter(|l| l.2 == trapdoor)
            .collect::<Vec<_>>()
    );
    client.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // The refused trapdoor, from the tile east of it.
    let refused = [3653, 3519];
    let start = [refused[0] + 1, refused[1], 0];
    write_save(players, "traceone", "phasnot", start, &[]);
    let (code, client) = Client::login(address, "phasnot").await;
    assert_eq!(code, 2, "phasnot's login");
    let mut client = client.unwrap();
    client
        .until(Duration::from_secs(10), "phasnot's rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    client.pump(Duration::from_secs(1)).await;
    let from = client.messages.len();
    let updates = client.updates.len();
    let frames = client.frames.len();
    client
        .send(scenery_option1(5267, refused[0], refused[1]))
        .await;
    // The arrival faced the trapdoor before asking the zones.
    client
        .until_pinging(
            Duration::from_secs(10),
            "phasnot facing the trapdoor",
            |c| {
                c.updates[updates..].iter().any(|(_, u)| {
                    u.extended.iter().any(|e| {
                        e.fields
                            .iter()
                            .any(|f| matches!(f, players::Field::FaceTile(_)))
                    })
                })
            },
        )
        .await;
    client.pump(Duration::from_secs(3)).await;
    assert_eq!(
        client.messages[from..],
        [],
        "the refused trapdoor answered (DoorManagingPlugin ran)"
    );
    assert_eq!(
        client.position(),
        start,
        "the refused trapdoor moved phasnot"
    );
    assert!(
        !client
            .locs
            .iter()
            .any(|&(n, _, tile, _, _)| n >= frames && tile == refused),
        "the refused trapdoor changed the scene"
    );
    eprintln!("phasnot faced the trapdoor 5267, which PhasmatysZone takes: refused, nothing sent");
    client.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // The listener path through a zone that lets "Prospect" pass.
    let rock = [3318, 9463];
    let start = [rock[0] + 1, rock[1], 0];
    write_save(players, "traceone", "campman", start, &[]);
    let (code, client) = Client::login(address, "campman").await;
    assert_eq!(code, 2, "campman's login");
    let mut client = client.unwrap();
    client
        .until(Duration::from_secs(10), "campman's rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    let from = client.messages.len();
    client.send(scenery_option2(19012, rock[0], rock[1])).await;
    client
        .until_pinging(Duration::from_secs(15), "the prospected mithril", |c| {
            said(c, from, "You examine the rock for ores...")
        })
        .await;
    client
        .until_pinging(Duration::from_secs(15), "the mithril", |c| {
            c.messages[from..]
                .iter()
                .any(|(_, m)| m.starts_with("This rock contains") && m.contains("ithril"))
        })
        .await;
    eprintln!("campman prospected mithril inside MiningCampZone (the listener path)");
    client.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The lock part of the gather scenario.
async fn pick_part(address: std::net::SocketAddr, players: &std::path::Path) {
    let said =
        |c: &Client, from: usize, line: &str| c.messages[from..].iter().any(|(_, m)| m == line);
    // PickableDoorHandler: the level 1 door of East Ardougne (34812, on
    // the east edge of its tile). West of it is the locked side.
    let door = [2672, 3308];
    let locked = [door[0], door[1], 0];
    let unlocked = [door[0] + 1, door[1], 0];
    write_save(players, "traceone", "lockman", locked, &[]);
    let (code, thief) = Client::login(address, "lockman").await;
    assert_eq!(code, 2, "lockman's login");
    let mut thief = thief.unwrap();
    thief
        .until(Duration::from_secs(10), "lockman's rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    let from = thief.messages.len();
    thief.send(scenery_option1(34812, door[0], door[1])).await;
    thief
        .until_pinging(Duration::from_secs(8), "the locked door", |c| {
            said(c, from, "The door is locked.")
        })
        .await;
    assert_eq!(thief.position(), locked);
    // A pick succeeds two times in three: click until one does.
    let mut attempts = 0;
    loop {
        attempts += 1;
        assert!(attempts <= 12, "lockman never picked the lock");
        let from = thief.messages.len();
        thief.send(scenery_option2(34812, door[0], door[1])).await;
        thief
            .until_pinging(Duration::from_secs(8), "an attempt at the lock", |c| {
                said(c, from, "You manage to pick the lock.")
                    || said(c, from, "You fail to pick the lock.")
            })
            .await;
        assert!(said(&thief, from, "You attempt to pick the lock."));
        if said(&thief, from, "You manage to pick the lock.") {
            break;
        }
    }
    thief
        .until_pinging(
            Duration::from_secs(8),
            "the walk through the picked door",
            |c| c.position() == unlocked,
        )
        .await;
    thief.pump(Duration::from_secs(3)).await;
    let experience = thief.skills.get(&17).map(|s| s.1);
    assert_eq!(experience, Some(3), "lockman's thieving experience");
    let from = thief.messages.len();
    thief.send(scenery_option2(34812, door[0], door[1])).await;
    thief
        .until_pinging(Duration::from_secs(8), "the unlocked side", |c| {
            said(c, from, "The door is already unlocked.")
        })
        .await;
    assert_eq!(thief.position(), unlocked);
    thief.send(scenery_option1(34812, door[0], door[1])).await;
    thief
        .until_pinging(Duration::from_secs(8), "the way back", |c| {
            said(c, from, "You go through the door.") && c.position() == locked
        })
        .await;
    eprintln!(
        "lockman found the door locked, picked it in {attempts} attempts, and opened it from the other side"
    );
    thief.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The herblore part of the gather scenario: HerbCleanListener's "Clean"
/// option and PotionMixingListener with HerblorePulse. Without the Druidic
/// Ritual nothing is cleaned. With it, at Herblore 3: a grimy ranarr is
/// refused by its level, two grimy guams are cleaned, "All" in the skill
/// dialogue (309) makes two guam potions (unf) from three vials, "Make 1"
/// mixes one attack potion and, with one of each left, a second use mixes
/// the other without a dialogue.
async fn herb_part(address: std::net::SocketAddr, players: &std::path::Path) {
    let said =
        |c: &Client, from: usize, line: &str| c.messages[from..].iter().any(|(_, m)| m == line);
    let count = |c: &Client, from: usize, line: &str| {
        c.messages[from..].iter().filter(|(_, m)| m == line).count()
    };
    let amount = |c: &Client, id: i32| -> i32 {
        c.containers
            .get(&93)
            .map(|slots| {
                slots
                    .values()
                    .filter(|(item, _)| *item == id)
                    .map(|(_, amount)| *amount)
                    .sum()
            })
            .unwrap_or(0)
    };
    let slot_of = |c: &Client, id: i32| -> i32 {
        c.containers[&93]
            .iter()
            .filter(|(_, (item, _))| *item == id)
            .map(|(slot, _)| *slot)
            .min()
            .expect("the item's slot")
    };
    let shown = |c: &Client, from: usize, pointer: i32, what: &str| {
        c.texts[from..]
            .iter()
            .any(|(_, at, t)| *at == pointer && t.contains(what))
    };
    let start = [3222, 3218, 0];
    write_save(players, "traceone", "herbnovice", start, &[(0, 199, 1)]);
    let (code, novice) = Client::login(address, "herbnovice").await;
    assert_eq!(code, 2, "herbnovice's login");
    let mut novice = novice.unwrap();
    novice
        .until(Duration::from_secs(10), "herbnovice's rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    let from = novice.messages.len();
    novice.send(item_option1(199, 0)).await;
    novice
        .until_pinging(Duration::from_secs(20), "the quest's refusal", |c| {
            said(
                c,
                from,
                "You must have completed the Druidic Ritual quest before you can use Herblore.",
            )
        })
        .await;
    assert_eq!(amount(&novice, 199), 1, "the herb stays grimy");
    novice.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    let inventory = [
        (0, 199, 1),
        (1, 199, 1),
        (2, 227, 1),
        (3, 227, 1),
        (4, 227, 1),
        (5, 221, 1),
        (6, 221, 1),
        (7, 207, 1),
    ];
    write_save_with(players, "traceone", "herbman", start, &inventory, |save| {
        save["skills"][15]["static"] = Value::String("3".into());
        save["skills"][15]["dynamic"] = Value::String("3".into());
        // The experience stays under the 175 an unfinished tutorial caps it at.
        save["skills"][15]["experience"] = Value::String("0.0".into());
        // Druidic Ritual (quest index 48) complete.
        save["quests"]["questStages"] = serde_json::json!([{"questId": "48", "questStage": "100"}]);
    });
    let (code, herb) = Client::login(address, "herbman").await;
    assert_eq!(code, 2, "herbman's login");
    let mut herb = herb.unwrap();
    herb.until(Duration::from_secs(10), "herbman's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let from = herb.messages.len();
    herb.send(item_option1(207, 7)).await;
    herb.until_pinging(Duration::from_secs(20), "the ranarr's level", |c| {
        said(
            c,
            from,
            "You cannot clean this herb. You need a Herblore level of 25 to attempt this.",
        )
    })
    .await;
    for (slot, cleaned) in [(0, 1), (1, 2)] {
        herb.send(item_option1(199, slot)).await;
        herb.until_pinging(Duration::from_secs(20), "a cleaned guam", |c| {
            amount(c, 249) == cleaned
                && count(c, from, "You clean the dirt from the guam leaf.") == cleaned as usize
        })
        .await;
    }
    assert_eq!(
        (amount(&herb, 199), amount(&herb, 207)),
        (0, 1),
        "both guams are clean and the ranarr is not"
    );
    let experience = herb.skills.get(&15).map(|s| s.1);
    assert_eq!(experience, Some(5), "two guams are 5 experience");

    // Two herbs and three vials: the dialogue, and "All" asks for three.
    let texts = herb.texts.len();
    herb.send(use_item_on_item(249, 0, 227, 2)).await;
    herb.until_pinging(Duration::from_secs(20), "the unfinished dialogue", |c| {
        shown(c, texts, (309 << 16) | 6, "Guam")
    })
    .await;
    herb.send(continue_option(309, 3)).await;
    herb.until_pinging(Duration::from_secs(30), "two guam potions", |c| {
        amount(c, 91) == 2 && count(c, from, "You put the Guam leaf into the vial of water.") == 2
    })
    .await;
    herb.pump(Duration::from_secs(3)).await;
    assert_eq!(
        (amount(&herb, 249), amount(&herb, 227), amount(&herb, 91)),
        (0, 1, 2),
        "the third vial has no herb"
    );
    assert_eq!(
        herb.skills.get(&15).map(|s| s.1),
        Some(5),
        "an unfinished potion is no experience"
    );

    // Two of each: the dialogue and "Make 1". Then one of each: at once.
    let texts = herb.texts.len();
    let (unfinished, eye) = (slot_of(&herb, 91), slot_of(&herb, 221));
    herb.send(use_item_on_item(221, eye, 91, unfinished)).await;
    herb.until_pinging(Duration::from_secs(20), "the potion dialogue", |c| {
        shown(c, texts, (309 << 16) | 6, "Attack")
    })
    .await;
    herb.send(continue_option(309, 6)).await;
    herb.until_pinging(Duration::from_secs(30), "the first attack potion", |c| {
        amount(c, 121) == 1 && count(c, from, "You mix the eye of newt into your potion.") == 1
    })
    .await;
    herb.pump(Duration::from_secs(3)).await;
    assert_eq!(
        (amount(&herb, 91), amount(&herb, 221), amount(&herb, 121)),
        (1, 1, 1),
        "Make 1 mixes one potion"
    );
    let texts = herb.texts.len();
    let (unfinished, eye) = (slot_of(&herb, 91), slot_of(&herb, 221));
    herb.send(use_item_on_item(91, unfinished, 221, eye)).await;
    herb.until_pinging(Duration::from_secs(30), "the second attack potion", |c| {
        amount(c, 121) == 2 && count(c, from, "You mix the eye of newt into your potion.") == 2
    })
    .await;
    assert!(
        !shown(&herb, texts, (309 << 16) | 6, "Attack"),
        "one of each mixes without a dialogue"
    );
    herb.pump(Duration::from_secs(3)).await;
    assert_eq!(
        (amount(&herb, 91), amount(&herb, 221)),
        (0, 0),
        "both potions are mixed"
    );
    let experience = herb.skills.get(&15).map(|s| s.1);
    assert_eq!(experience, Some(55), "two attack potions are 50 experience");
    eprintln!(
        "herbman cleaned two guams, made two guam potions (unf) and mixed two attack potions"
    );
    herb.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The grinding, herb tar and barbarian mix part of the gather scenario:
/// GrindItemPlugin and HerbTarPlugin through `UseWithHandler.run`'s
/// item-on-item pulse, and BarbarianMixListener. Without the barbarian
/// training attribute roe on an attack potion is nothing interesting. With
/// it at 1, at Herblore 19 with the Druidic Ritual: "All" grinds two
/// unicorn horns, "Make 1" grinds ten of 25 fishing bait, "All" makes two
/// guam tars from 30 swamp tar and the roe makes an attack mix with Otto's
/// hint.
async fn grind_part(address: std::net::SocketAddr, players: &std::path::Path) {
    let said =
        |c: &Client, from: usize, line: &str| c.messages[from..].iter().any(|(_, m)| m == line);
    let count = |c: &Client, from: usize, line: &str| {
        c.messages[from..].iter().filter(|(_, m)| m == line).count()
    };
    let amount = |c: &Client, id: i32| -> i32 {
        c.containers
            .get(&93)
            .map(|slots| {
                slots
                    .values()
                    .filter(|(item, _)| *item == id)
                    .map(|(_, amount)| *amount)
                    .sum()
            })
            .unwrap_or(0)
    };
    let slot_of = |c: &Client, id: i32| -> i32 {
        c.containers[&93]
            .iter()
            .filter(|(_, (item, _))| *item == id)
            .map(|(slot, _)| *slot)
            .min()
            .expect("the item's slot")
    };
    let shown = |c: &Client, from: usize, pointer: i32, what: &str| {
        c.texts[from..]
            .iter()
            .any(|(_, at, t)| *at == pointer && t.contains(what))
    };
    let start = [3222, 3218, 0];
    write_save(
        players,
        "traceone",
        "mixnovice",
        start,
        &[(0, 123, 1), (1, 11324, 1)],
    );
    let (code, novice) = Client::login(address, "mixnovice").await;
    assert_eq!(code, 2, "mixnovice's login");
    let mut novice = novice.unwrap();
    novice
        .until(Duration::from_secs(10), "mixnovice's rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    let from = novice.messages.len();
    novice.send(use_item_on_item(11324, 1, 123, 0)).await;
    novice
        .until_pinging(Duration::from_secs(20), "the untrained mix", |c| {
            said(c, from, "Nothing interesting happens.")
        })
        .await;
    assert_eq!(
        (
            amount(&novice, 123),
            amount(&novice, 11324),
            amount(&novice, 11429)
        ),
        (1, 1, 0),
        "nothing is mixed without the barbarian training"
    );
    novice.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    let inventory = [
        (0, 233, 1),
        (1, 237, 1),
        (2, 237, 1),
        (3, 1939, 30),
        (4, 249, 1),
        (5, 249, 1),
        (6, 123, 1),
        (7, 11324, 1),
        (8, 313, 25),
    ];
    write_save_with(players, "traceone", "grindman", start, &inventory, |save| {
        save["skills"][15]["static"] = Value::String("19".into());
        save["skills"][15]["dynamic"] = Value::String("19".into());
        // The experience stays under the 175 an unfinished tutorial caps it at.
        save["skills"][15]["experience"] = Value::String("0.0".into());
        // Druidic Ritual (quest index 48) complete.
        save["quests"]["questStages"] = serde_json::json!([{"questId": "48", "questStage": "100"}]);
        // BarbarianTraining.attributeHerblore at 1: Otto has explained the mixes.
        save.as_object_mut()
            .unwrap()
            .entry("attributes")
            .or_insert_with(|| Value::Array(vec![]))
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({"key": "barbtraining:herblore", "type": "int", "value": "1"}));
    });
    let (code, grind) = Client::login(address, "grindman").await;
    assert_eq!(code, 2, "grindman's login");
    let mut grind = grind.unwrap();
    grind
        .until(Duration::from_secs(10), "grindman's rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    let from = grind.messages.len();

    // Two horns on the pestle and mortar: the dialogue, and "All" asks for two.
    let texts = grind.texts.len();
    grind.send(use_item_on_item(237, 1, 233, 0)).await;
    grind
        .until_pinging(Duration::from_secs(20), "the grinding dialogue", |c| {
            shown(c, texts, (309 << 16) | 6, "nicorn")
        })
        .await;
    grind.send(continue_option(309, 3)).await;
    grind
        .until_pinging(Duration::from_secs(30), "two horns ground", |c| {
            amount(c, 235) == 2
        })
        .await;
    grind.pump(Duration::from_secs(3)).await;
    assert_eq!(
        (
            amount(&grind, 237),
            amount(&grind, 235),
            amount(&grind, 233)
        ),
        (0, 2, 1),
        "both horns are dust and the pestle and mortar stays"
    );

    // 25 fishing bait, "Make 1": one reward grinds ten.
    let texts = grind.texts.len();
    grind.send(use_item_on_item(313, 8, 233, 0)).await;
    grind
        .until_pinging(Duration::from_secs(20), "the bait dialogue", |c| {
            shown(c, texts, (309 << 16) | 6, "bait")
        })
        .await;
    grind.send(continue_option(309, 6)).await;
    grind
        .until_pinging(Duration::from_secs(30), "ten bait ground", |c| {
            amount(c, 12129) == 10
        })
        .await;
    grind.pump(Duration::from_secs(3)).await;
    assert_eq!(
        (amount(&grind, 313), amount(&grind, 12129)),
        (15, 10),
        "Make 1 grinds ten of the bait"
    );
    assert_eq!(
        grind.skills.get(&15).map(|s| s.1),
        Some(0),
        "grinding is no experience"
    );

    // Two clean guams on 30 swamp tar: "All" asks for the two guams.
    let texts = grind.texts.len();
    let (guam, tar) = (slot_of(&grind, 249), slot_of(&grind, 1939));
    grind.send(use_item_on_item(249, guam, 1939, tar)).await;
    grind
        .until_pinging(Duration::from_secs(20), "the tar dialogue", |c| {
            shown(c, texts, (309 << 16) | 6, "tar")
        })
        .await;
    grind.send(continue_option(309, 3)).await;
    grind
        .until_pinging(Duration::from_secs(40), "two guam tars", |c| {
            amount(c, 10142) == 30 && count(c, from, "You add the guam to the swamp tar.") == 2
        })
        .await;
    grind.pump(Duration::from_secs(3)).await;
    assert_eq!(
        (
            amount(&grind, 249),
            amount(&grind, 1939),
            amount(&grind, 10142)
        ),
        (0, 0, 30),
        "each guam takes 15 swamp tar and makes 15 guam tar"
    );
    assert_eq!(
        grind.skills.get(&15).map(|s| s.1),
        Some(60),
        "two guam tars are 60 experience"
    );

    // Roe on an attack potion (2) with the training at 1: the mix and Otto's hint.
    let texts = grind.texts.len();
    let (roe, potion) = (slot_of(&grind, 11324), slot_of(&grind, 123));
    grind.send(use_item_on_item(11324, roe, 123, potion)).await;
    grind
        .until_pinging(Duration::from_secs(20), "the attack mix", |c| {
            amount(c, 11429) == 1 && said(c, from, "You combine your potion with the fish eggs.")
        })
        .await;
    grind
        .until_pinging(Duration::from_secs(10), "Otto's hint", |c| {
            c.texts[texts..]
                .iter()
                .any(|(_, _, t)| t.contains("barbarian ways"))
        })
        .await;
    assert_eq!(
        (amount(&grind, 123), amount(&grind, 11324)),
        (0, 0),
        "the potion and the roe are used"
    );
    assert_eq!(
        grind.skills.get(&15).map(|s| s.1),
        Some(68),
        "an attack mix is 8 experience"
    );
    eprintln!(
        "grindman ground two unicorn horns and ten fishing bait, made two guam tars and an attack mix"
    );
    grind.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The crafting tools part of the gather scenario.
async fn gem_part(address: std::net::SocketAddr, players: &std::path::Path) {
    let said =
        |c: &Client, from: usize, line: &str| c.messages[from..].iter().any(|(_, m)| m == line);
    let amount = |c: &Client, id: i32| -> i32 {
        c.containers
            .get(&93)
            .map(|slots| {
                slots
                    .values()
                    .filter(|(item, _)| *item == id)
                    .map(|(_, amount)| *amount)
                    .sum()
            })
            .unwrap_or(0)
    };
    let slot_of = |c: &Client, id: i32| -> i32 {
        c.containers[&93]
            .iter()
            .filter(|(_, (item, _))| *item == id)
            .map(|(slot, _)| *slot)
            .min()
            .expect("the item's slot")
    };
    let shown = |c: &Client, from: usize, pointer: i32, what: &str| {
        c.texts[from..]
            .iter()
            .any(|(_, at, t)| *at == pointer && t.contains(what))
    };
    // GemCutPlugin, ChiselLimestonePlugin, AmuletStringingPlugin and
    // SilverStringingListener: a chisel, two uncut sapphires, an uncut opal,
    // an uncut diamond, a limestone, two balls of wool, a gold amulet and
    // an unstrung symbol, at Crafting 20.
    let start = [3222, 3218, 0];
    let inventory = [
        (0, 1755, 1),
        (1, 1623, 1),
        (2, 1623, 1),
        (3, 1625, 1),
        (4, 1617, 1),
        (5, 3211, 1),
        (6, 1759, 1),
        (7, 1759, 1),
        (8, 1673, 1),
        (9, 1714, 1),
    ];
    write_save_with(players, "traceone", "gemman", start, &inventory, |save| {
        save["skills"][12]["static"] = Value::String("20".into());
        save["skills"][12]["dynamic"] = Value::String("20".into());
        // The experience stays under the 175 an unfinished tutorial caps it at.
        save["skills"][12]["experience"] = Value::String("0.0".into());
    });
    let (code, gem) = Client::login(address, "gemman").await;
    assert_eq!(code, 2, "gemman's login");
    let mut gem = gem.unwrap();
    gem.until(Duration::from_secs(10), "gemman's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let from = gem.messages.len();

    // The chisel on one of two uncut sapphires: the dialogue, and "All"
    // cuts both.
    let texts = gem.texts.len();
    gem.send(use_item_on_item(1755, 0, 1623, 1)).await;
    gem.until_pinging(Duration::from_secs(20), "the gem dialogue", |c| {
        shown(c, texts, (309 << 16) | 6, "apphire")
    })
    .await;
    gem.send(continue_option(309, 3)).await;
    gem.until_pinging(Duration::from_secs(30), "two sapphires cut", |c| {
        amount(c, 1607) == 2
    })
    .await;
    gem.pump(Duration::from_secs(3)).await;
    assert_eq!(
        (amount(&gem, 1623), amount(&gem, 1607), amount(&gem, 1755)),
        (0, 2, 1),
        "both sapphires are cut and the chisel stays"
    );
    assert_eq!(
        gem.skills.get(&12).map(|s| s.1),
        Some(100),
        "two sapphires are 100 experience"
    );

    // The one uncut opal on the chisel: no dialogue, one cut.
    let (opal, chisel) = (slot_of(&gem, 1625), slot_of(&gem, 1755));
    gem.send(use_item_on_item(1625, opal, 1755, chisel)).await;
    gem.until_pinging(Duration::from_secs(30), "the opal cut", |c| {
        amount(c, 1609) == 1
    })
    .await;
    gem.pump(Duration::from_secs(3)).await;
    assert_eq!(
        (amount(&gem, 1625), gem.skills.get(&12).map(|s| s.1)),
        (0, Some(110)),
        "an opal is 10 experience"
    );

    // The uncut diamond needs Crafting 43.
    let diamond = slot_of(&gem, 1617);
    gem.send(use_item_on_item(1755, chisel, 1617, diamond))
        .await;
    gem.until_pinging(Duration::from_secs(20), "the diamond's refusal", |c| {
        said(
            c,
            from,
            "You need a crafting level of 43 to craft this gem.",
        )
    })
    .await;
    gem.pump(Duration::from_secs(3)).await;
    assert_eq!(
        (amount(&gem, 1617), amount(&gem, 1601)),
        (1, 0),
        "the diamond stays uncut"
    );

    // The chisel on the limestone: a brick on the pulse's second tick.
    let limestone = slot_of(&gem, 3211);
    gem.send(use_item_on_item(1755, chisel, 3211, limestone))
        .await;
    gem.until_pinging(Duration::from_secs(30), "the limestone brick", |c| {
        amount(c, 3420) == 1
    })
    .await;
    gem.pump(Duration::from_secs(3)).await;
    assert_eq!(
        (amount(&gem, 3211), gem.skills.get(&12).map(|s| s.1)),
        (0, Some(116)),
        "a limestone brick is 6 experience"
    );

    // A ball of wool on the gold amulet: the strung amulet, no experience.
    let (wool, amulet) = (slot_of(&gem, 1759), slot_of(&gem, 1673));
    gem.send(use_item_on_item(1759, wool, 1673, amulet)).await;
    gem.until_pinging(Duration::from_secs(20), "the strung amulet", |c| {
        amount(c, 1692) == 1
    })
    .await;
    assert_eq!(
        (amount(&gem, 1673), amount(&gem, 1759)),
        (0, 1),
        "the amulet and one ball of wool are used"
    );

    // The other ball of wool on the unstrung symbol: SilverStringingListener.
    let (wool, symbol) = (slot_of(&gem, 1759), slot_of(&gem, 1714));
    gem.send(use_item_on_item(1759, wool, 1714, symbol)).await;
    gem.until_pinging(Duration::from_secs(20), "the strung symbol", |c| {
        amount(c, 1716) == 1
    })
    .await;
    assert_eq!(
        (
            amount(&gem, 1714),
            amount(&gem, 1759),
            gem.skills.get(&12).map(|s| s.1)
        ),
        (0, 0, Some(116)),
        "the symbol and the wool are used and stringing is no experience"
    );
    eprintln!(
        "gemman cut two sapphires and an opal, was refused a diamond, made a limestone brick and strung an amulet and a symbol"
    );
    gem.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The crafting stations part of the gather scenario: SpinSpinningWheelPlugin
/// and SpinningInterface at the Lumbridge Castle wheel 36970, then
/// SilverCraftingListener at the Al Kharid furnace 11666.
async fn stations_part(address: std::net::SocketAddr, players: &std::path::Path) {
    let said =
        |c: &Client, from: usize, line: &str| c.messages[from..].iter().any(|(_, m)| m == line);
    let amount = |c: &Client, id: i32| -> i32 {
        c.containers
            .get(&93)
            .map(|slots| {
                slots
                    .values()
                    .filter(|(item, _)| *item == id)
                    .map(|(_, amount)| *amount)
                    .sum()
            })
            .unwrap_or(0)
    };
    // Four wool and a flax beside the wheel on the castle's first floor, at
    // Crafting 1.
    let start = [3210, 3214, 1];
    let inventory = [
        (0, 1737, 1),
        (1, 1737, 1),
        (2, 1737, 1),
        (3, 1737, 1),
        (4, 1779, 1),
    ];
    write_save_with(players, "traceone", "spinman", start, &inventory, |save| {
        save["skills"][12]["static"] = Value::String("1".into());
        save["skills"][12]["dynamic"] = Value::String("1".into());
        save["skills"][12]["experience"] = Value::String("0.0".into());
    });
    let (code, spin) = Client::login(address, "spinman").await;
    assert_eq!(code, 2, "spinman's login");
    let mut spin = spin.unwrap();
    spin.until(Duration::from_secs(10), "spinman's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let from = spin.messages.len();

    // "Spin": the interface. Yak hair is not held and flax needs Crafting 10.
    let opened = spin.opened.len();
    spin.send(scenery_option1(36970, 3209, 3212)).await;
    spin.until_pinging(Duration::from_secs(20), "the spinning interface", |c| {
        c.opened[opened..].iter().any(|(_, id)| *id == 459)
    })
    .await;
    spin.send(button(459, 35)).await;
    spin.until_pinging(Duration::from_secs(20), "the yak hair's refusal", |c| {
        said(c, from, "You need hair to make this.")
    })
    .await;
    spin.send(button(459, 17)).await;
    spin.until_pinging(Duration::from_secs(20), "the flax's refusal", |c| {
        said(c, from, "You need a crafting level of 10 to make this.")
    })
    .await;
    // The refused pulse closed the interface. "Make All" (opcode 124) of
    // the ball of wool (button 19): one every four ticks.
    let opened = spin.opened.len();
    spin.send(scenery_option1(36970, 3209, 3212)).await;
    spin.until_pinging(
        Duration::from_secs(20),
        "the spinning interface again",
        |c| c.opened[opened..].iter().any(|(_, id)| *id == 459),
    )
    .await;
    spin.send(if_button(124, 459, 19, -1)).await;
    spin.until_pinging(Duration::from_secs(40), "four balls of wool", |c| {
        amount(c, 1759) == 4
    })
    .await;
    spin.pump(Duration::from_secs(3)).await;
    assert_eq!(
        (amount(&spin, 1737), amount(&spin, 1779)),
        (0, 1),
        "the wool is spun and the flax stays"
    );
    assert_eq!(
        spin.skills.get(&12).map(|s| s.1),
        Some(10),
        "four balls of wool are 10 experience"
    );
    eprintln!("spinman was refused yak hair and flax and spun four balls of wool");
    spin.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // Two silver bars and a holy mould at the Al Kharid furnace, at
    // Crafting 20.
    let start = [3274, 3187, 0];
    let inventory = [(0, 2355, 1), (1, 2355, 1), (2, 1599, 1)];
    write_save_with(
        players,
        "traceone",
        "silverman",
        start,
        &inventory,
        |save| {
            save["skills"][12]["static"] = Value::String("20".into());
            save["skills"][12]["dynamic"] = Value::String("20".into());
            // The experience stays under the 175 an unfinished tutorial caps it at.
            save["skills"][12]["experience"] = Value::String("0.0".into());
        },
    );
    let (code, silver) = Client::login(address, "silverman").await;
    assert_eq!(code, 2, "silverman's login");
    let mut silver = silver.unwrap();
    silver
        .until(Duration::from_secs(10), "silverman's rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    let from = silver.messages.len();
    let frames = silver.frames.len();
    let opened = silver.opened.len();
    silver
        .send(use_with_scenery(2355, 0, 11666, 3272, 3185))
        .await;
    silver
        .until_pinging(
            Duration::from_secs(20),
            "the silver casting interface",
            |c| c.opened[opened..].iter().any(|(_, id)| *id == 438),
        )
        .await;
    // onOpen(438): the nine item models (server opcode 50).
    silver.pump(Duration::from_secs(1)).await;
    assert_eq!(
        silver.frames[frames..]
            .iter()
            .filter(|f| f.opcode == 50)
            .count(),
        9,
        "the nine item models of the silver casting interface"
    );
    // The tiara's mould is not held.
    silver.send(button(438, 44)).await;
    silver
        .until_pinging(Duration::from_secs(20), "the tiara's refusal", |c| {
            said(c, from, "You need a tiara mould to make this item.")
        })
        .await;
    // "Make All" (opcode 124) of the unstrung symbol (button 16): the
    // second one five ticks after the first.
    silver.send(if_button(124, 438, 16, -1)).await;
    silver
        .until_pinging(Duration::from_secs(40), "two unstrung symbols", |c| {
            amount(c, 1714) == 2
        })
        .await;
    silver.pump(Duration::from_secs(3)).await;
    assert_eq!(
        (amount(&silver, 2355), amount(&silver, 1599)),
        (0, 1),
        "both bars are cast and the mould stays"
    );
    assert_eq!(
        silver.skills.get(&12).map(|s| s.1),
        Some(100),
        "two unstrung symbols are 100 experience"
    );
    eprintln!("silverman was refused a tiara and cast two unstrung symbols at the furnace");
    silver.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The jewellery part of the gather scenario: JewelleryCraftPlugin and
/// JewelleryInterface at the Al Kharid furnace 11666.
async fn jewellery_part(address: std::net::SocketAddr, players: &std::path::Path) {
    let said =
        |c: &Client, from: usize, line: &str| c.messages[from..].iter().any(|(_, m)| m == line);
    let amount = |c: &Client, id: i32| -> i32 {
        c.containers
            .get(&93)
            .map(|slots| {
                slots
                    .values()
                    .filter(|(item, _)| *item == id)
                    .map(|(_, amount)| *amount)
                    .sum()
            })
            .unwrap_or(0)
    };
    // Two gold bars, a ring mould and a sapphire, at Crafting 10.
    let start = [3274, 3187, 0];
    let inventory = [(0, 2357, 1), (1, 2357, 1), (2, 1592, 1), (3, 1607, 1)];
    write_save_with(players, "traceone", "ringman", start, &inventory, |save| {
        save["skills"][12]["static"] = Value::String("10".into());
        save["skills"][12]["dynamic"] = Value::String("10".into());
        // The experience stays under the 175 an unfinished tutorial caps it at.
        save["skills"][12]["experience"] = Value::String("0.0".into());
    });
    let (code, ring) = Client::login(address, "ringman").await;
    assert_eq!(code, 2, "ringman's login");
    let mut ring = ring.unwrap();
    ring.until(Duration::from_secs(10), "ringman's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let from = ring.messages.len();
    let (opened, frames) = (ring.opened.len(), ring.frames.len());
    ring.send(use_with_scenery(2357, 0, 11666, 3272, 3185))
        .await;
    ring.until_pinging(Duration::from_secs(20), "the jewellery interface", |c| {
        c.opened[opened..].iter().any(|(_, id)| *id == 446)
    })
    .await;
    // open(): an item model (server opcode 50) for each of the eight rings
    // and none for the necklaces, amulets and bracelets without a mould.
    ring.pump(Duration::from_secs(1)).await;
    assert_eq!(
        ring.frames[frames..]
            .iter()
            .filter(|f| f.opcode == 50)
            .count(),
        8,
        "the item models of the eight rings"
    );
    // A sapphire ring needs Crafting 20; a necklace needs its mould.
    ring.send(button(446, 22)).await;
    ring.until_pinging(
        Duration::from_secs(20),
        "the sapphire ring's refusal",
        |c| {
            said(
                c,
                from,
                "You need a crafting level of 20 to craft a sapphire ring.",
            )
        },
    )
    .await;
    ring.send(button(446, 42)).await;
    ring.until_pinging(Duration::from_secs(20), "the necklace's refusal", |c| {
        said(c, from, "You don't have the required mould to make this.")
    })
    .await;
    // "Make All" (opcode 124) of the gold ring (button 20): one every five
    // ticks.
    ring.send(if_button(124, 446, 20, -1)).await;
    ring.until_pinging(Duration::from_secs(40), "two gold rings", |c| {
        amount(c, 1635) == 2
    })
    .await;
    ring.pump(Duration::from_secs(3)).await;
    assert_eq!(
        (
            amount(&ring, 2357),
            amount(&ring, 1592),
            amount(&ring, 1607)
        ),
        (0, 1, 1),
        "both bars are cast and the mould and the sapphire stay"
    );
    assert_eq!(
        ring.skills.get(&12).map(|s| s.1),
        Some(30),
        "two gold rings are 30 experience"
    );
    eprintln!("ringman was refused a sapphire ring and a necklace and cast two gold rings");
    ring.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The leather part of the gather scenario: LeatherCraftPlugin,
/// LeatherCraftInterface, LeatherCraftDialogue and the three pulses.
async fn leather_part(address: std::net::SocketAddr, players: &std::path::Path) {
    let said =
        |c: &Client, from: usize, line: &str| c.messages[from..].iter().any(|(_, m)| m == line);
    let read = |c: &Client, from: usize, what: &str| {
        c.texts[from..].iter().any(|(_, _, t)| t.contains(what))
    };
    let amount = |c: &Client, id: i32| -> i32 {
        c.containers
            .get(&93)
            .map(|slots| {
                slots
                    .values()
                    .filter(|(item, _)| *item == id)
                    .map(|(_, amount)| *amount)
                    .sum()
            })
            .unwrap_or(0)
    };
    // A needle, one thread, two leather, a hard leather and three green
    // dragon leather, at Crafting 30.
    let start = [3222, 3218, 0];
    let inventory = [
        (0, 1733, 1),
        (1, 1734, 1),
        (2, 1741, 1),
        (3, 1741, 1),
        (4, 1743, 1),
        (5, 1745, 3),
    ];
    write_save_with(players, "traceone", "hideman", start, &inventory, |save| {
        save["skills"][12]["static"] = Value::String("30".into());
        save["skills"][12]["dynamic"] = Value::String("30".into());
        // The experience stays under the 175 an unfinished tutorial caps it at.
        save["skills"][12]["experience"] = Value::String("0.0".into());
    });
    let (code, hide) = Client::login(address, "hideman").await;
    assert_eq!(code, 2, "hideman's login");
    let mut hide = hide.unwrap();
    hide.until(Duration::from_secs(10), "hideman's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let from = hide.messages.len();

    // The needle on leather: the interface 154. A coif needs Crafting 38.
    let (opened, texts) = (hide.opened.len(), hide.texts.len());
    hide.send(use_item_on_item(1733, 0, 1741, 2)).await;
    hide.until_pinging(Duration::from_secs(20), "the leather interface", |c| {
        c.opened[opened..].iter().any(|(_, id)| *id == 154)
    })
    .await;
    hide.send(button(154, 33)).await;
    hide.until_pinging(Duration::from_secs(20), "the coif's refusal", |c| {
        read(c, texts, "You need a crafting level of 38 to make a coif.")
    })
    .await;
    // "Make All" (opcode 124) of the gloves (button 29): two pairs, five
    // ticks each. A reel of thread has five uses, so the thread stays.
    let opened = hide.opened.len();
    hide.send(use_item_on_item(1733, 0, 1741, 2)).await;
    hide.until_pinging(
        Duration::from_secs(20),
        "the leather interface again",
        |c| c.opened[opened..].iter().any(|(_, id)| *id == 154),
    )
    .await;
    hide.send(if_button(124, 154, 29, -1)).await;
    hide.until_pinging(Duration::from_secs(40), "two pairs of gloves", |c| {
        amount(c, 1059) == 2
    })
    .await;
    hide.pump(Duration::from_secs(3)).await;
    assert!(
        said(&hide, from, "You make a pair of leather gloves."),
        "the gloves' message"
    );
    assert_eq!(
        (
            amount(&hide, 1741),
            amount(&hide, 1734),
            amount(&hide, 1733)
        ),
        (0, 1, 1),
        "both leather are used and the thread has charges left"
    );
    assert_eq!(
        hide.skills.get(&12).map(|s| s.1),
        Some(27),
        "two pairs of gloves are 27.6 experience"
    );

    // The needle on hard leather: the chatbox 309, and its button 6 makes one
    // hardleather body.
    let texts = hide.texts.len();
    hide.send(use_item_on_item(1733, 0, 1743, 4)).await;
    hide.until_pinging(Duration::from_secs(20), "the hardleather dialogue", |c| {
        c.texts[texts..]
            .iter()
            .any(|(_, at, t)| *at == (309 << 16 | 6) && t.contains("Hardleather body"))
    })
    .await;
    hide.send(continue_option(309, 6)).await;
    hide.until_pinging(Duration::from_secs(40), "a hardleather body", |c| {
        amount(c, 1131) == 1
    })
    .await;
    hide.pump(Duration::from_secs(2)).await;
    assert_eq!(
        (amount(&hide, 1743), hide.skills.get(&12).map(|s| s.1)),
        (0, Some(62)),
        "the hard leather is used for 35 experience"
    );

    // The needle on green dragon leather: the chatbox 304 with the three
    // names; a body needs Crafting 63.
    let texts = hide.texts.len();
    hide.send(use_item_on_item(1733, 0, 1745, 5)).await;
    hide.until_pinging(Duration::from_secs(20), "the dragonhide dialogue", |c| {
        c.texts[texts..]
            .iter()
            .any(|(_, at, t)| *at == (304 << 16 | 16) && t.contains("chaps"))
    })
    .await;
    let texts = hide.texts.len();
    hide.send(continue_option(304, 7)).await;
    hide.until_pinging(Duration::from_secs(20), "the body's refusal", |c| {
        read(c, texts, "You need a crafting level of 63 to make")
    })
    .await;
    assert_eq!(amount(&hide, 1745), 3, "the dragon leather stays");
    eprintln!(
        "hideman was refused a coif and a dragonhide body and made two pairs of gloves and a hardleather body"
    );
    hide.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The pottery part of the gather scenario: `potman` in the Crafting Guild
/// is refused a pot lid, spins a bowl and two pots
/// on the wheel, and fires them in the oven, from its "fire" option and
/// from an unfired pot used on it.
async fn pottery_part(address: std::net::SocketAddr, players: &std::path::Path) {
    const WHEEL: (i32, i32) = (2935, 3289);
    const OVEN: (i32, i32) = (2929, 3292);
    let said =
        |c: &Client, from: usize, line: &str| c.messages[from..].iter().any(|(_, m)| m == line);
    let amount = |c: &Client, id: i32| -> i32 {
        c.containers
            .get(&93)
            .map(|slots| {
                slots
                    .values()
                    .filter(|(item, _)| *item == id)
                    .map(|(_, amount)| *amount)
                    .sum()
            })
            .unwrap_or(0)
    };
    let slot_of = |c: &Client, id: i32| -> i32 {
        let slots = c.containers.get(&93).expect("potman's inventory");
        let found = slots.iter().find(|(_, (item, _))| *item == id);
        *found.expect("the item's slot").0
    };
    // Three soft clay, at Crafting 8.
    let start = [2936, 3290, 0];
    let inventory = [(0, 1761, 1), (1, 1761, 1), (2, 1761, 1)];
    write_save_with(players, "traceone", "potman", start, &inventory, |save| {
        save["skills"][12]["static"] = Value::String("8".into());
        save["skills"][12]["dynamic"] = Value::String("8".into());
        // The experience stays under the 175 an unfinished tutorial caps it at.
        save["skills"][12]["experience"] = Value::String("0.0".into());
    });
    let (code, pot) = Client::login(address, "potman").await;
    assert_eq!(code, 2, "potman's login");
    let mut pot = pot.unwrap();
    pot.until(Duration::from_secs(10), "potman's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let from = pot.messages.len();

    // Soft clay on the wheel: the five-option chatbox (306) with the five
    // unfired items. A pot lid needs Crafting 25. The interpreter takes one
    // from the child, so the lid's "Make 1" (button 25) is child 26.
    let texts = pot.texts.len();
    pot.send(use_with_scenery(1761, 0, 2642, WHEEL.0, WHEEL.1))
        .await;
    pot.until_pinging(Duration::from_secs(20), "the wheel's dialogue", |c| {
        c.texts[texts..]
            .iter()
            .any(|(_, at, t)| *at == (306 << 16 | 18) && t.contains("Bowl"))
    })
    .await;
    pot.send(continue_option(306, 26)).await;
    pot.until_pinging(Duration::from_secs(20), "the lid's refusal", |c| {
        said(c, from, "You need a crafting level of 25 to make this.")
    })
    .await;
    // "Make 1" of the bowl (button 17, child 18): five ticks.
    let texts = pot.texts.len();
    pot.send(use_with_scenery(1761, 0, 2642, WHEEL.0, WHEEL.1))
        .await;
    pot.until_pinging(Duration::from_secs(20), "the wheel's dialogue again", |c| {
        c.texts[texts..]
            .iter()
            .any(|(_, at, _)| *at == (306 << 16 | 18))
    })
    .await;
    pot.send(continue_option(306, 18)).await;
    pot.until_pinging(Duration::from_secs(40), "an unfired bowl", |c| {
        amount(c, 1791) == 1 && said(c, from, "You make the soft clay into an unfired bowl.")
    })
    .await;
    // "Make 5" of the pot (button 8, child 9) with two soft clay: two pots, then the
    // pulse's refusal.
    let texts = pot.texts.len();
    let clay = slot_of(&pot, 1761);
    pot.send(use_with_scenery(1761, clay, 2642, WHEEL.0, WHEEL.1))
        .await;
    pot.until_pinging(
        Duration::from_secs(20),
        "the wheel's dialogue for the pots",
        |c| {
            c.texts[texts..]
                .iter()
                .any(|(_, at, _)| *at == (306 << 16 | 18))
        },
    )
    .await;
    pot.send(continue_option(306, 9)).await;
    pot.until_pinging(Duration::from_secs(60), "two unfired pots", |c| {
        amount(c, 1787) == 2 && said(c, from, "You need soft clay in order to do this.")
    })
    .await;
    assert_eq!(
        (amount(&pot, 1761), pot.skills.get(&12).map(|s| s.1)),
        (0, Some(30)),
        "the soft clay is spun for 18 and twice 6.3 experience"
    );

    // The oven's "fire" option: the chatbox with the five products; "Make 1"
    // of the bowl fires the one bowl.
    let (texts, messages) = (pot.texts.len(), pot.messages.len());
    pot.send(scenery_option1(2643, OVEN.0, OVEN.1)).await;
    pot.until_pinging(Duration::from_secs(20), "the oven's dialogue", |c| {
        c.texts[texts..]
            .iter()
            .any(|(_, at, t)| *at == (306 << 16 | 18) && t.contains("owl"))
    })
    .await;
    pot.send(continue_option(306, 18)).await;
    pot.until_pinging(Duration::from_secs(40), "a bowl", |c| {
        amount(c, 1923) == 1
            && said(c, from, "You put the unfired bowl in the oven.")
            && said(c, from, "You remove a bowl from the oven.")
    })
    .await;
    pot.pump(Duration::from_secs(2)).await;
    assert!(
        !said(&pot, messages, "You need a bowl in order to do this."),
        "a pulse of one ends without another check"
    );
    // An unfired pot on the oven: "Make 10" (button 7, child 8) fires the two pots,
    // then the pulse's refusal.
    let texts = pot.texts.len();
    let unfired = slot_of(&pot, 1787);
    pot.send(use_with_scenery(1787, unfired, 2643, OVEN.0, OVEN.1))
        .await;
    pot.until_pinging(
        Duration::from_secs(20),
        "the oven's dialogue for the pots",
        |c| {
            c.texts[texts..]
                .iter()
                .any(|(_, at, _)| *at == (306 << 16 | 18))
        },
    )
    .await;
    pot.send(continue_option(306, 8)).await;
    pot.until_pinging(Duration::from_secs(60), "two pots", |c| {
        amount(c, 1931) == 2 && said(c, from, "You need a pot in order to do this.")
    })
    .await;
    assert!(
        said(&pot, from, "You remove a empty pot from the oven."),
        "the pot's message"
    );
    assert_eq!(
        (
            amount(&pot, 1787),
            amount(&pot, 1791),
            pot.skills.get(&12).map(|s| s.1)
        ),
        (0, 0, Some(58)),
        "nothing unfired is left, for 15 and twice 6.3 experience more"
    );
    eprintln!("potman was refused a pot lid, spun a bowl and two pots and fired them");
    pot.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The weaving part of the gather scenario: `loomman` at the loom of the
/// farm south of Falador is refused an empty sack, weaves a strip of cloth
/// and weaves a basket, which updates the Falador diary.
async fn weaving_part(address: std::net::SocketAddr, players: &std::path::Path) {
    const LOOM: (i32, i32) = (3039, 3287);
    let said =
        |c: &Client, from: usize, line: &str| c.messages[from..].iter().any(|(_, m)| m == line);
    let amount = |c: &Client, id: i32| -> i32 {
        c.containers
            .get(&93)
            .map(|slots| {
                slots
                    .values()
                    .filter(|(item, _)| *item == id)
                    .map(|(_, amount)| *amount)
                    .sum()
            })
            .unwrap_or(0)
    };
    // Four balls of wool, six willow branches and three jute fibres, at
    // Crafting 36.
    let start = [3038, 3289, 0];
    let mut inventory = vec![(0, 1759, 1), (1, 1759, 1), (2, 1759, 1), (3, 1759, 1)];
    inventory.extend((4..10).map(|slot| (slot, 5933, 1)));
    inventory.extend((10..13).map(|slot| (slot, 5931, 1)));
    write_save_with(players, "traceone", "loomman", start, &inventory, |save| {
        save["skills"][12]["static"] = Value::String("36".into());
        save["skills"][12]["dynamic"] = Value::String("36".into());
        // The experience stays under the 175 an unfinished tutorial caps it at.
        save["skills"][12]["experience"] = Value::String("0.0".into());
    });
    let (code, loom) = Client::login(address, "loomman").await;
    assert_eq!(code, 2, "loomman's login");
    let mut loom = loom.unwrap();
    loom.until(Duration::from_secs(10), "loomman's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let from = loom.messages.len();

    // The loom's "weave" option (its second): the three-option chatbox (304) with the
    // three products. The interpreter takes one from the child, so the
    // sack's "Make 1" (button 7) is child 8. A sack needs four jute fibres.
    let texts = loom.texts.len();
    loom.send(scenery_option2(8717, LOOM.0, LOOM.1)).await;
    loom.until_pinging(Duration::from_secs(20), "the loom's dialogue", |c| {
        c.texts[texts..]
            .iter()
            .any(|(_, at, t)| *at == (304 << 16 | 12) && t.contains("Basket"))
    })
    .await;
    loom.send(continue_option(304, 8)).await;
    loom.until_pinging(Duration::from_secs(20), "the sack's refusal", |c| {
        said(c, from, "You need 4 jute fibres to weave an empty sack.")
    })
    .await;
    // "Make 5" of the cloth (button 14, child 15) with four balls of wool:
    // one strip, then the pulse's refusal.
    let texts = loom.texts.len();
    loom.send(scenery_option2(8717, LOOM.0, LOOM.1)).await;
    loom.until_pinging(
        Duration::from_secs(20),
        "the loom's dialogue for the cloth",
        |c| {
            c.texts[texts..]
                .iter()
                .any(|(_, at, _)| *at == (304 << 16 | 12))
        },
    )
    .await;
    loom.send(continue_option(304, 15)).await;
    loom.until_pinging(Duration::from_secs(40), "a strip of cloth", |c| {
        amount(c, 3224) == 1
            && said(
                c,
                from,
                "You weave the balls of wool into a strip of cloth.",
            )
            && said(
                c,
                from,
                "You need 4 balls of wool to weave a strip of cloth.",
            )
    })
    .await;
    // "Make 1" of the basket (button 11, child 12): six willow branches,
    // and the Falador diary's task at this loom.
    let texts = loom.texts.len();
    loom.send(scenery_option2(8717, LOOM.0, LOOM.1)).await;
    loom.until_pinging(
        Duration::from_secs(20),
        "the loom's dialogue for the basket",
        |c| {
            c.texts[texts..]
                .iter()
                .any(|(_, at, _)| *at == (304 << 16 | 12))
        },
    )
    .await;
    loom.send(continue_option(304, 12)).await;
    loom.until_pinging(Duration::from_secs(40), "a basket", |c| {
        amount(c, 5376) == 1
            && said(c, from, "You weave the willow branches into a basket.")
            && said(c, from, "Achievement Diary has been updated.")
    })
    .await;
    loom.pump(Duration::from_secs(2)).await;
    assert_eq!(
        (
            amount(&loom, 1759),
            amount(&loom, 5933),
            amount(&loom, 5931),
            loom.skills.get(&12).map(|s| s.1)
        ),
        (0, 0, 3, Some(68)),
        "the wool and the branches are woven for 12 and 56 experience"
    );
    assert!(
        said(
            &loom,
            from,
            "Well done! You have completed a medium task in the Falador area. Your"
        ),
        "the Falador diary's task"
    );
    eprintln!("loomman was refused a sack and wove a strip of cloth and a basket");
    loom.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The agility part of the gather scenario: one lap of the Gnome
/// Stronghold course (GnomeStrongholdCourse over AgilityHandler): the log
/// balance and the tightrope walked with the render animation, the two
/// nets and the two trees climbed, and the pipe squeezed through with
/// three forced movements (the ForceMove mask). Every obstacle's
/// experience and the lap's 39 come to 86.5.
async fn agility_part(address: std::net::SocketAddr, players: &std::path::Path) {
    let said =
        |c: &Client, from: usize, line: &str| c.messages[from..].iter().any(|(_, m)| m == line);
    let start = [2474, 3438, 0];
    write_save_with(players, "traceone", "gnomerun", start, &[], |_| {});
    let (code, run) = Client::login(address, "gnomerun").await;
    assert_eq!(code, 2, "gnomerun's login");
    let mut run = run.unwrap();
    run.until(Duration::from_secs(10), "gnomerun's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let from = run.messages.len();
    // The plane of a climb is the player update's (no rebuild follows).
    let at = |c: &Client, to: [i32; 3]| {
        c.base.is_some() && {
            let [x, y, _] = c.position();
            [x, y, c.players.plane] == to
        }
    };

    // The log balance: walked to its start tile (getDestination), then
    // seven tiles south over eight ticks.
    run.send(scenery_option1(2295, 2474, 3435)).await;
    run.until_pinging(Duration::from_secs(30), "across the log", |c| {
        at(c, [2474, 3429, 0]) && said(c, from, "...You make it safely to the other side.")
    })
    .await;
    // The obstacle's lock outlasts its pulse by a tick.
    run.pump(Duration::from_millis(1500)).await;
    // The first net: one plane up, a tile south of the net.
    run.send(scenery_option1(2285, 2473, 3425)).await;
    run.until_pinging(Duration::from_secs(30), "over the first net", |c| {
        at(c, [2473, 3424, 1])
    })
    .await;
    // The obstacle's lock outlasts its pulse by a tick.
    run.pump(Duration::from_millis(1500)).await;
    // The tree branch to the platform.
    run.send(scenery_option1(35970, 2473, 3422)).await;
    run.until_pinging(Duration::from_secs(30), "up the tree", |c| {
        at(c, [2473, 3420, 2]) && said(c, from, "...To the platform above.")
    })
    .await;
    // The obstacle's lock outlasts its pulse by a tick.
    run.pump(Duration::from_millis(1500)).await;
    // The tightrope from its start tile, six tiles east.
    run.send(scenery_option1(2312, 2478, 3420)).await;
    run.until_pinging(Duration::from_secs(30), "across the tightrope", |c| {
        at(c, [2483, 3420, 2]) && said(c, from, "You carefully cross the tightrope.")
    })
    .await;
    // The obstacle's lock outlasts its pulse by a tick.
    run.pump(Duration::from_millis(1500)).await;
    // Down the tree.
    run.send(scenery_option1(2314, 2486, 3419)).await;
    run.until_pinging(Duration::from_secs(30), "down the tree", |c| {
        at(c, [2487, 3420, 0]) && said(c, from, "You land on the ground.")
    })
    .await;
    // The obstacle's lock outlasts its pulse by a tick.
    run.pump(Duration::from_millis(1500)).await;
    // The second net: from the tile south of it, two tiles north.
    run.send(scenery_option1(2286, 2485, 3426)).await;
    run.until_pinging(Duration::from_secs(30), "over the second net", |c| {
        c.base.is_some() && c.position()[1] == 3427
    })
    .await;
    // The obstacle's lock outlasts its pulse by a tick.
    run.pump(Duration::from_millis(1500)).await;
    // The western pipe: from the tile south of it, three forced movements
    // to the far side.
    let updates = run.updates.len();
    run.send(scenery_option1(154, 2484, 3431)).await;
    run.until_pinging(Duration::from_secs(40), "through the pipe", |c| {
        at(c, [2484, 3437, 0])
    })
    .await;
    run.pump(Duration::from_secs(2)).await;
    let base = run.base.expect("a rebuild");
    let moves: Vec<_> = run.updates[updates..]
        .iter()
        .flat_map(|(_, u)| &u.extended)
        .filter(|e| e.index == players::SELF)
        .flat_map(|e| &e.fields)
        .filter_map(|f| match f {
            players::Field::ForcedMovement {
                start,
                destination,
                direction,
                ..
            } => Some((*start, *destination, *direction)),
            _ => None,
        })
        .collect();
    let scene = |x: i32, y: i32| [x - base[0], y - base[1]];
    assert_eq!(
        moves,
        vec![
            (scene(2484, 3430), scene(2484, 3433), 0),
            (scene(2484, 3433), scene(2484, 3435), 0),
            (scene(2484, 3435), scene(2484, 3437), 0),
        ],
        "the pipe's three ForceMove masks, northwards"
    );
    assert_eq!(
        run.skills.get(&16).map(|s| s.1),
        Some(86),
        "a lap's agility experience (86.5)"
    );
    eprintln!("gnomerun ran a lap of the Gnome Stronghold course: {moves:?}");
    run.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The Barbarian Outpost agility part of the gather scenario: at Agility 99
/// no obstacle fails. A lap: the rope swing, the log, the net, the ledge,
/// the ladder down (ClimbActionHandler) and the three low walls.
async fn barbarian_part(address: std::net::SocketAddr, players: &std::path::Path) {
    let said =
        |c: &Client, from: usize, line: &str| c.messages[from..].iter().any(|(_, m)| m == line);
    let at = |c: &Client, to: [i32; 3]| {
        c.base.is_some() && {
            let [x, y, _] = c.position();
            [x, y, c.players.plane] == to
        }
    };
    let agile = |save: &mut Value| {
        save["skills"][16]["static"] = Value::String("99".into());
        save["skills"][16]["dynamic"] = Value::String("99".into());
        // The experience stays under the 175 an unfinished tutorial caps it at.
        save["skills"][16]["experience"] = Value::String("0.0".into());
    };
    write_save_with(players, "traceone", "barbrun", [2551, 3556, 0], &[], agile);
    let (code, run) = Client::login(address, "barbrun").await;
    assert_eq!(code, 2, "barbrun's login");
    let mut run = run.unwrap();
    run.until(Duration::from_secs(10), "barbrun's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let from = run.messages.len();
    // The rope swing: walked to (2551, 3554) (getDestination), then a
    // forced movement south over the pit.
    let updates = run.updates.len();
    run.send(scenery_option1(2282, 2551, 3550)).await;
    run.until_pinging(Duration::from_secs(30), "over the rope swing", |c| {
        at(c, [2551, 3549, 0]) && said(c, from, "You skillfully swing across.")
    })
    .await;
    let base = run.base.expect("a rebuild");
    let swung = run.updates[updates..]
        .iter()
        .flat_map(|(_, u)| &u.extended)
        .filter(|e| e.index == players::SELF)
        .flat_map(|e| &e.fields)
        .any(|f| {
            matches!(f, players::Field::ForcedMovement { start, destination, .. }
                if *start == [2551 - base[0], 3554 - base[1]]
                    && *destination == [2551 - base[0], 3549 - base[1]])
        });
    assert!(swung, "the rope swing's ForceMove mask");
    run.pump(Duration::from_millis(1500)).await;
    // The log balance, from its east end.
    run.send(scenery_option1(2294, 2550, 3546)).await;
    run.until_pinging(Duration::from_secs(30), "across the log", |c| {
        at(c, [2541, 3546, 0]) && said(c, from, "...You make it safely to the other side.")
    })
    .await;
    run.pump(Duration::from_millis(1500)).await;
    // The net, a tile west and a plane up.
    run.send(scenery_option1(20211, 2538, 3545)).await;
    run.until_pinging(Duration::from_secs(30), "up the net", |c| {
        c.base.is_some() && c.players.plane == 1 && said(c, from, "You climb the netting...")
    })
    .await;
    run.pump(Duration::from_millis(1500)).await;
    // The ledge, four tiles west.
    run.send(scenery_option1(2302, 2535, 3547)).await;
    run.until_pinging(Duration::from_secs(30), "across the ledge", |c| {
        at(c, [2532, 3547, 1]) && said(c, from, "You skillfully edge across the gap.")
    })
    .await;
    run.pump(Duration::from_millis(1500)).await;
    assert_eq!(
        run.skills.get(&16).map(|s| s.1),
        Some(65),
        "the rope, log, net and ledge's agility experience (65.5)"
    );
    // Down the ladder beside the ledge.
    run.send(scenery_option1(3205, 2532, 3545)).await;
    run.until_pinging(Duration::from_secs(30), "down the ladder", |c| {
        c.base.is_some() && c.players.plane == 0
    })
    .await;
    run.pump(Duration::from_millis(1500)).await;
    for (n, x) in [2536, 2539, 2542].into_iter().enumerate() {
        run.send(scenery_option1(1948, x, 3553)).await;
        run.until_pinging(Duration::from_secs(30), "over a low wall", |c| {
            at(c, [x + 1, 3553, 0])
                && c.messages[from..]
                    .iter()
                    .filter(|(_, m)| m == "You climb the low wall...")
                    .count()
                    > n
        })
        .await;
        run.pump(Duration::from_millis(1500)).await;
    }
    // The last wall flags the sixth obstacle: the lap's 46.2 is paid.
    assert_eq!(
        run.skills.get(&16).map(|s| s.1),
        Some(152),
        "a lap's agility experience (152.2)"
    );
    eprintln!("barbrun ran a lap of the Barbarian Outpost course");
    run.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // At Agility 1 the log fails unless the second Math.random draw is under
    // a fiftieth of the first (about one time in a hundred): the walk to the
    // middle of the log, then the swim pulse, whose own walk out of the
    // water is AgilityHandler.walk's MovementPulse to its start tile.
    write_save_with(players, "traceone", "swimrun", [2551, 3549, 0], &[], |_| {});
    let (code, swim) = Client::login(address, "swimrun").await;
    assert_eq!(code, 2, "swimrun's login");
    let mut swim = swim.unwrap();
    swim.until(Duration::from_secs(10), "swimrun's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let from = swim.messages.len();
    swim.send(scenery_option1(2294, 2550, 3546)).await;
    swim.until_pinging(Duration::from_secs(40), "off the log", |c| {
        at(c, [2545, 3542, 0]) || said(c, from, "...You make it safely to the other side.")
    })
    .await;
    if said(&swim, from, "...You make it safely to the other side.") {
        eprintln!("swimrun crossed the log at Agility 1 (the rare success)");
    } else {
        assert!(
            said(
                &swim,
                from,
                "...You loose your footing and fall into the water."
            ) && said(&swim, from, "Something in the water bites you."),
            "the swim pulse's messages"
        );
        eprintln!("swimrun fell off the log and swam out of the water");
    }
    swim.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The agility shortcuts part of the gather scenario: CrumblingWallShortcut
/// west over Falador's crumbling wall 11844, FenceJumpShortcut's walk to
/// (3240, 3331) and jump north over Varrock's fence 9300, and the same fence
/// refused below Agility 13 with AgilityShortcut's dialogue.
async fn shortcuts_part(address: std::net::SocketAddr, players: &std::path::Path) {
    let at = |c: &Client, to: [i32; 3]| {
        c.base.is_some() && {
            let [x, y, _] = c.position();
            [x, y, c.players.plane] == to
        }
    };
    let level = |n: &'static str| {
        move |save: &mut Value| {
            save["skills"][16]["static"] = Value::String(n.into());
            save["skills"][16]["dynamic"] = Value::String(n.into());
        }
    };
    let login = |name: &'static str, start: [i32; 3], agility: &'static str| async move {
        write_save_with(players, "traceone", name, start, &[], level(agility));
        let (code, client) = Client::login(address, name).await;
        assert_eq!(code, 2, "{name}'s login");
        let mut client = client.unwrap();
        client
            .until(
                Duration::from_secs(10),
                "the shortcut player's rebuild",
                |c| c.base.is_some() && !c.updates.is_empty(),
            )
            .await;
        client
    };
    let mut wall = login("wallrun", [2936, 3355, 0], "99").await;
    let updates = wall.updates.len();
    wall.send(scenery_option1(11844, 2935, 3355)).await;
    wall.until_pinging(Duration::from_secs(20), "over the crumbling wall", |c| {
        at(c, [2934, 3355, 0])
    })
    .await;
    let base = wall.base.expect("a rebuild");
    let climbed = wall.updates[updates..]
        .iter()
        .flat_map(|(_, u)| &u.extended)
        .filter(|e| e.index == players::SELF)
        .flat_map(|e| &e.fields)
        .any(|f| {
            matches!(f, players::Field::ForcedMovement { start, destination, .. }
                if *start == [2936 - base[0], 3355 - base[1]]
                    && *destination == [2934 - base[0], 3355 - base[1]])
        });
    assert!(climbed, "the crumbling wall's ForceMove mask");
    eprintln!("wallrun climbed over the crumbling wall");
    wall.writer.close(1000, "logout").await.unwrap();

    let mut fence = login("fencerun", [3240, 3328, 0], "99").await;
    fence.send(scenery_option1(9300, 3240, 3335)).await;
    fence
        .until_pinging(Duration::from_secs(30), "over the fence", |c| {
            at(c, [3240, 3335, 0])
        })
        .await;
    eprintln!("fencerun jumped the Varrock fence");
    fence.writer.close(1000, "logout").await.unwrap();

    let mut low = login("fencelow", [3240, 3331, 0], "1").await;
    let from = low.texts.len();
    low.send(scenery_option1(9300, 3240, 3335)).await;
    low.until_pinging(Duration::from_secs(20), "the fence's level dialogue", |c| {
        // The interpreter may wrap the line: the texts joined by spaces.
        let joined: Vec<&str> = c.texts[from..].iter().map(|(_, _, t)| t.as_str()).collect();
        joined
            .join(" ")
            .contains("You need an Agility level of at least 13 to negotiate this obstacle.")
    })
    .await;
    eprintln!("fencelow was refused the fence below Agility 13");
    low.pump(Duration::from_millis(1500)).await;
    assert!(
        at(&low, [3240, 3331, 0]),
        "fencelow stays south of the fence"
    );
    low.writer.close(1000, "logout").await.unwrap();

    // PipeShortcut: Edgeville dungeon's pipe 29370 at (3150, 9906), from its
    // west end six tiles east.
    let mut pipe = login("piperun", [3149, 9906, 0], "99").await;
    pipe.send(scenery_option1(29370, 3150, 9906)).await;
    pipe.until_pinging(Duration::from_secs(30), "through the pipe", |c| {
        at(c, [3155, 9906, 0])
    })
    .await;
    eprintln!("piperun squeezed through the Edgeville dungeon pipe");
    pipe.writer.close(1000, "logout").await.unwrap();

    // MonkeyBarShortcut: Edgeville dungeon's bars 29375 from the north end
    // (3120, 9969). The ForceMovement swings to (3120, 9968); the pulse's
    // second tick reads the location before that teleport is applied
    // (9969), so the walk's MovementPulse goes to (3120, 9968). That pulse
    // first runs a tick later, after the teleport, as in the original's one
    // pulse queue: the walk crosses to (3120, 9965) and the last step
    // forceWalks to (3120, 9964) with the 14 experience. The booted
    // original ends on the same tile (docs/agility.md).
    let mut bars = login("barsrun", [3120, 9970, 0], "99").await;
    let from = bars.messages.len();
    bars.send(scenery_option1(29375, 3120, 9969)).await;
    bars.until_pinging(Duration::from_secs(40), "across the monkey bars", |c| {
        at(c, [3120, 9964, 0])
            && c.skills.get(&16).is_some_and(|s| s.1 == 14)
            && !c.messages[from..]
                .iter()
                .any(|(_, m)| m == "I can't reach that.")
    })
    .await;
    eprintln!("barsrun swung across the Edgeville monkey bars to (3120, 9964)");
    bars.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The agility courses and shortcuts after the first shortcuts
/// (`RS09_LIVE_SCENARIOS=agilitymore` runs them alone).
async fn agility_more_parts(address: std::net::SocketAddr, players: &std::path::Path) {
    brimhaven_part(address, players).await;
    pyramid_part(address, players).await;
    wilderness_course_part(address, players).await;
    shortcuts_more_part(address, players).await;
    listeners_part(address, players).await;
}

/// The arena's hint icon target (HintIcon 217 of a location, the last
/// one sent).
fn brim_hint(c: &Client) -> Option<[i32; 2]> {
    c.frames.iter().rev().find_map(|f| {
        let p = &f.payload;
        (f.opcode == 217 && p.len() >= 7 && p[0] & 0x3f == 2 && p[1] > 0).then(|| {
            [
                i32::from(i16::from_be_bytes([p[2], p[3]])),
                i32::from(i16::from_be_bytes([p[4], p[5]])),
            ]
        })
    })
}

/// The Brimhaven agility arena at Agility 99 (which never fails): logged
/// in on the ladder's platform (2805, 9589, 3) the zone opens overlay 5
/// and points the hint icon at a dispenser; the rope swing 3566 at
/// (2806, 9585) swings to (2806, 9582) for 20; the dispenser 3608 at
/// (2805, 9579) is tagged (or refused when the arrow is elsewhere); the
/// pillars from 3578 at (2805, 9576) to (2805, 9570) for 18; the walk west
/// steps on the floor spikes at (2800, 9568), whose jump lands on
/// (2798, 9568) for 26; the dispenser 3581 at (2794, 9568). The arena's
/// pulse swaps the saw blade 3567 in at (2788, 9579). Then Pirate Jackie's
/// trade opens the ticket exchange 6, whose buttons buy 240 experience
/// for one ticket and a toadflax for three, and the exit ladder 3618
/// climbs to the hut at (2809, 3193, 0).
async fn brimhaven_part(address: std::net::SocketAddr, players: &std::path::Path) {
    let said =
        |c: &Client, from: usize, line: &str| c.messages[from..].iter().any(|(_, m)| m == line);
    const ARROW: &str = "Tag the pillar indicated by the yellow arrow to get an Agility ticket.";
    const FIRST: &str =
        "You get tickets by tagging more than one pillar in a row, tag the next pillar!";
    let mut run = agile_login(address, players, "brimrun", [2805, 9589, 3], "99", &[]).await;
    run.until_pinging(
        Duration::from_secs(20),
        "the arena's overlay and arrow",
        |c| c.opened.iter().any(|(_, id)| *id == 5) && brim_hint(c).is_some(),
    )
    .await;
    let hint = brim_hint(&run).unwrap();
    eprintln!("brimrun entered the arena; the arrow points at {hint:?}");
    let from = run.messages.len();
    run.send(scenery_option1(3566, 2806, 9585)).await;
    run.until_pinging(Duration::from_secs(30), "across the rope swing", |c| {
        stands(c, [2806, 9582, 3]) && agility_xp(c) == Some(20)
    })
    .await;
    run.pump(Duration::from_millis(1500)).await;
    eprintln!("brimrun swung across to (2806, 9582)");
    let expect = if hint == [2805, 9579] { FIRST } else { ARROW };
    run.send(scenery_option1(3608, 2805, 9579)).await;
    run.until_pinging(Duration::from_secs(20), "the first dispenser", |c| {
        said(c, from, expect)
    })
    .await;
    eprintln!("brimrun tagged (2805, 9579): {expect:?}");
    run.send(scenery_option1(3578, 2805, 9576)).await;
    run.until_pinging(Duration::from_secs(40), "along the pillars", |c| {
        stands(c, [2805, 9570, 3]) && agility_xp(c) == Some(38)
    })
    .await;
    run.pump(Duration::from_millis(1500)).await;
    eprintln!("brimrun jumped the pillars to (2805, 9570)");
    run.send(actions::worldspace_walk(2796, 9568, false)).await;
    run.until_pinging(Duration::from_secs(40), "over the floor spikes", |c| {
        stands(c, [2798, 9568, 3]) && agility_xp(c) == Some(64)
    })
    .await;
    run.pump(Duration::from_millis(1500)).await;
    eprintln!("brimrun jumped the floor spikes to (2798, 9568)");
    let from = run.messages.len();
    let expect = if hint == [2794, 9568] { FIRST } else { ARROW };
    run.send(scenery_option1(3581, 2794, 9568)).await;
    run.until_pinging(Duration::from_secs(20), "the second dispenser", |c| {
        said(c, from, expect)
    })
    .await;
    eprintln!("brimrun tagged (2794, 9568): {expect:?}");
    run.until_pinging(Duration::from_secs(20), "the saw blade", |c| {
        c.locs
            .iter()
            .any(|(_, added, at, _, id)| *added && *at == [2788, 9579] && *id == 3567)
    })
    .await;
    eprintln!("brimrun saw the saw blade at (2788, 9579)");
    run.writer.close(1000, "logout").await.unwrap();

    // The ticket exchange: thirty tickets.
    let mut buyer = agile_login(
        address,
        players,
        "brimbuyer",
        [2809, 3192, 0],
        "1",
        &[(0, 2996, 30)],
    )
    .await;
    buyer
        .until_pinging(Duration::from_secs(20), "Pirate Jackie", |c| {
            !nearest_npcs(c, &[1055]).is_empty()
        })
        .await;
    let jackie = nearest_npcs(&buyer, &[1055])[0].0 as i32;
    let from = buyer.messages.len();
    let opened = buyer.opened.len();
    buyer.send(npc_option(3, jackie)).await;
    buyer
        .until_pinging(Duration::from_secs(20), "the ticket exchange", |c| {
            c.opened[opened..].iter().any(|(_, id)| *id == 6)
        })
        .await;
    buyer
        .until_pinging(Duration::from_secs(20), "the Agility skill", |c| {
            c.skills.contains_key(&16)
        })
        .await;
    let before = agility_xp(&buyer).unwrap();
    buyer.send(button(6, 21)).await;
    buyer
        .until_pinging(Duration::from_secs(20), "the experience", |c| {
            said(c, from, "You have been granted some Agility experience!")
                && agility_xp(c) == Some(before + 240)
        })
        .await;
    buyer.send(button(6, 8)).await;
    buyer
        .until_pinging(Duration::from_secs(20), "the toadflax", |c| {
            said(c, from, "You have been granted a Toadflax.")
                && c.containers.get(&93).is_some_and(|inv| {
                    inv.values().any(|(id, _)| *id == 2998)
                        && inv.values().any(|&(id, n)| id == 2996 && n == 26)
                })
        })
        .await;
    eprintln!("brimbuyer traded four tickets for 240 experience and a toadflax");
    buyer.writer.close(1000, "logout").await.unwrap();

    // The exit ladder.
    let mut out = agile_login(address, players, "brimexit", [2805, 9589, 3], "1", &[]).await;
    out.pump(Duration::from_millis(1500)).await;
    out.send(scenery_option1(3618, 2805, 9590)).await;
    out.until_pinging(Duration::from_secs(20), "up the exit ladder", |c| {
        stands(c, [2809, 3193, 0])
    })
    .await;
    eprintln!("brimexit climbed out to the hut");
    out.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// AgilityPyramidCourse at Agility 99 (which never fails): the stairs 10857
/// at (3354, 2831, 0) up to (3354, 2833, 1); the walk north to the low wall
/// 10865, whose path enters the rolling block's tiles at (3354, 2841, 1)
/// (the zone's move hook stops the walk and RollingBlock's forceWalk takes
/// the player two tiles on with 12 experience); the low wall to
/// (3354, 2850, 1) with 8 more; the ledge 10860 at (3364, 2851, 1) with 52.
/// Then the rocks 16536 refuse a player at Agility 29.
async fn pyramid_part(address: std::net::SocketAddr, players: &std::path::Path) {
    let said =
        |c: &Client, from: usize, line: &str| c.messages[from..].iter().any(|(_, m)| m == line);
    let mut run = agile_login(address, players, "pyrrun", [3354, 2829, 0], "99", &[]).await;
    let from = run.messages.len();
    run.send(scenery_option1(10857, 3354, 2831)).await;
    run.until_pinging(Duration::from_secs(30), "up the pyramid's stairs", |c| {
        stands(c, [3354, 2833, 1])
    })
    .await;
    run.pump(Duration::from_millis(1500)).await;
    run.send(scenery_option1(10865, 3354, 2849)).await;
    run.until_pinging(Duration::from_secs(40), "over the rolling block", |c| {
        agility_xp(c) == Some(12)
    })
    .await;
    run.pump(Duration::from_millis(3000)).await;
    eprintln!("pyrrun passed the rolling block to {:?}", run.position());
    run.send(scenery_option1(10865, 3354, 2849)).await;
    run.until_pinging(Duration::from_secs(40), "over the low wall", |c| {
        stands(c, [3354, 2850, 1]) && said(c, from, "... and make it over.")
    })
    .await;
    run.pump(Duration::from_millis(2000)).await;
    assert_eq!(
        agility_xp(&run),
        Some(20),
        "the block's 12 and the wall's 8"
    );
    run.send(scenery_option1(10860, 3364, 2851)).await;
    run.until_pinging(Duration::from_secs(40), "along the ledge", |c| {
        said(c, from, "You skillfully edge across the gap.") && agility_xp(c) == Some(72)
    })
    .await;
    run.pump(Duration::from_millis(3000)).await;
    eprintln!("pyrrun crossed the ledge to {:?}", run.position());
    assert!(said(&run, from, "You climb the low wall..."));
    run.writer.close(1000, "logout").await.unwrap();

    let mut low = agile_login(address, players, "pyrlow", [3352, 2828, 0], "29", &[]).await;
    let from = low.messages.len();
    low.send(scenery_option1(16536, 3351, 2828)).await;
    low.until_pinging(Duration::from_secs(20), "the rocks' level message", |c| {
        said(
            c,
            from,
            "You must be level 30 agility or higher to climb down the rocks.",
        )
    })
    .await;
    low.pump(Duration::from_millis(1500)).await;
    assert_eq!(low.position()[0], 3352, "pyrlow stays east of the rocks");
    eprintln!("pyrlow was refused the rocks below Agility 30");
    low.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// A grappler's save: the mithril grapple and a crossbow worn (unless
/// `gear` is false) and Ranged and Strength at `levels`.
fn grappler(gear: bool, levels: (i32, i32)) -> impl FnOnce(&mut Value) {
    move |save: &mut Value| {
        if gear {
            save["core_data"]["equipment"] = serde_json::json!([
                {"slot": "3", "id": "9185", "amount": "1", "charge": "1000"},
                {"slot": "13", "id": "9419", "amount": "1", "charge": "1000"}
            ]);
        }
        for (skill, level) in [(4, levels.0), (2, levels.1)] {
            save["skills"][skill]["static"] = Value::String(level.to_string());
            save["skills"][skill]["dynamic"] = Value::String(level.to_string());
        }
    }
}

/// StileShortcut and the grapples (InteractionListeners) part of the
/// agilitymore scenario.
async fn listeners_part(address: std::net::SocketAddr, players: &std::path::Path) {
    let shown = |c: &Client, from: usize, line: &str| {
        let joined: Vec<&str> = c.texts[from..].iter().map(|(_, _, t)| t.as_str()).collect();
        joined.join(" ").contains(line)
    };
    let said =
        |c: &Client, from: usize, line: &str| c.messages[from..].iter().any(|(_, m)| m == line);

    // Catherby's rocks (flagInstant: no walk), at Agility 32, Ranged 35 and
    // Strength 35: the grapple lands on (2869, 3430) sixteen ticks later.
    let mut cath = agile_login_with(
        address,
        players,
        "cathgrapple",
        [2866, 3429, 0],
        "32",
        &[],
        grappler(true, (35, 35)),
    )
    .await;
    cath.send(scenery_option1(17042, 2869, 3429)).await;
    cath.until_pinging(Duration::from_secs(40), "over the Catherby rocks", |c| {
        stands(c, [2869, 3430, 0])
    })
    .await;
    eprintln!("cathgrapple grappled the Catherby rocks to (2869, 3430)");
    cath.writer.close(1000, "logout").await.unwrap();
    // Without the gear: the dialogue; at Ranged 34: the levels' lines.
    let mut bare = agile_login_with(
        address,
        players,
        "cathbare",
        [2866, 3429, 0],
        "32",
        &[],
        grappler(false, (35, 35)),
    )
    .await;
    let from = bare.texts.len();
    bare.send(scenery_option1(17042, 2869, 3429)).await;
    bare.until_pinging(Duration::from_secs(20), "the gear dialogue", |c| {
        shown(
            c,
            from,
            "You need a Mithril crossbow and a Mithril grapple in order to do this.",
        )
    })
    .await;
    eprintln!("cathbare was refused without the crossbow and grapple");
    bare.writer.close(1000, "logout").await.unwrap();
    let mut low = agile_login_with(
        address,
        players,
        "cathlow",
        [2866, 3429, 0],
        "32",
        &[],
        grappler(true, (34, 35)),
    )
    .await;
    let from = low.texts.len();
    low.send(scenery_option1(17042, 2869, 3429)).await;
    low.until_pinging(Duration::from_secs(20), "the levels dialogue", |c| {
        shown(c, from, "You need at least 32 Agility, 35 Ranged,")
            && shown(c, from, "and 35 Strength to use this shortcut.")
    })
    .await;
    low.pump(Duration::from_millis(1500)).await;
    assert!(stands(&low, [2866, 3429, 0]), "cathlow stays on the shore");
    eprintln!("cathlow was refused below Ranged 35");
    low.writer.close(1000, "logout").await.unwrap();
    // Out of range: "Nothing interesting happens."
    let mut far = agile_login_with(
        address,
        players,
        "cathfar",
        [2863, 3429, 0],
        "32",
        &[],
        grappler(true, (35, 35)),
    )
    .await;
    let from = far.messages.len();
    far.send(scenery_option1(17042, 2869, 3429)).await;
    far.until_pinging(Duration::from_secs(20), "the out-of-range message", |c| {
        said(c, from, "Nothing interesting happens.")
    })
    .await;
    eprintln!("cathfar was too far from the rocks");
    far.writer.close(1000, "logout").await.unwrap();

    // Falador's north wall: up with the grapple (fade, teleport to the
    // wall top) and down again with "jump".
    let mut wall = agile_login_with(
        address,
        players,
        "faliwall",
        [3033, 3391, 0],
        "11",
        &[],
        grappler(true, (19, 37)),
    )
    .await;
    wall.send(scenery_option1(17049, 3033, 3390)).await;
    wall.until_pinging(Duration::from_secs(40), "up Falador's wall", |c| {
        stands(c, [3033, 3389, 1])
    })
    .await;
    wall.pump(Duration::from_millis(1500)).await;
    eprintln!("faliwall grappled up Falador's north wall");
    wall.send(scenery_option1(17051, 3033, 3390)).await;
    wall.until_pinging(Duration::from_secs(40), "down Falador's wall", |c| {
        stands(c, [3033, 3390, 0])
    })
    .await;
    eprintln!("faliwall jumped down again");
    wall.writer.close(1000, "logout").await.unwrap();

    // The stile 33842 at (3197, 3276) north of Lumbridge (rotation 0: its
    // destination override is the tile south of it for a player south of
    // it): the walk there, the forceMove over to (3197, 3277) and the
    // queued walk on to (3197, 3278).
    let mut stile = agile_login(address, players, "stileman", [3197, 3272, 0], "1", &[]).await;
    stile.send(scenery_option1(33842, 3197, 3276)).await;
    stile
        .until_pinging(Duration::from_secs(40), "over the stile", |c| {
            stands(c, [3197, 3278, 0])
        })
        .await;
    eprintln!("stileman climbed the stile");
    stile.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The tunnels, rock climbs, bar squeezes, basalt rocks, stepping stones and
/// rope swing part of the agilitymore scenario.
async fn shortcuts_more_part(address: std::net::SocketAddr, players: &std::path::Path) {
    let said =
        |c: &Client, from: usize, line: &str| c.messages[from..].iter().any(|(_, m)| m == line);
    let shown = |c: &Client, from: usize, line: &str| {
        let joined: Vec<&str> = c.texts[from..].iter().map(|(_, _, t)| t.as_str()).collect();
        joined.join(" ").contains(line)
    };

    // The Fremennik basalt rocks: across and back.
    let mut basalt = agile_login(address, players, "basaltman", [2522, 3597, 0], "1", &[]).await;
    basalt.send(scenery_option1(4550, 2522, 3595)).await;
    basalt
        .until_pinging(
            Duration::from_secs(30),
            "the jump to the basalt rock",
            |c| stands(c, [2522, 3595, 0]),
        )
        .await;
    basalt.pump(Duration::from_millis(4500)).await;
    basalt.send(scenery_option1(4551, 2522, 3597)).await;
    basalt
        .until_pinging(Duration::from_secs(30), "the jump back", |c| {
            stands(c, [2522, 3597, 0])
        })
        .await;
    eprintln!("basaltman jumped the basalt rocks there and back");
    basalt.writer.close(1000, "logout").await.unwrap();

    // The river Lum stepping stones (Agility 31).
    let mut stones = agile_login(address, players, "stoneman", [3149, 3363, 0], "31", &[]).await;
    stones.send(scenery_option1(9315, 3150, 3363)).await;
    stones
        .until_pinging(Duration::from_secs(40), "over the stepping stones", |c| {
            stands(c, [3154, 3363, 0])
        })
        .await;
    eprintln!("stoneman crossed the stepping stones");
    stones.writer.close(1000, "logout").await.unwrap();
    let mut low = agile_login(address, players, "stonelow", [3149, 3363, 0], "30", &[]).await;
    let from = low.messages.len();
    low.send(scenery_option1(9315, 3150, 3363)).await;
    low.until_pinging(Duration::from_secs(20), "the stones' level message", |c| {
        said(
            c,
            from,
            "You need an agility level of 31 for this shortcut.",
        )
    })
    .await;
    low.pump(Duration::from_millis(1500)).await;
    assert!(stands(&low, [3149, 3363, 0]), "stonelow stays on the bank");
    eprintln!("stonelow was refused the stepping stones below Agility 31");
    low.writer.close(1000, "logout").await.unwrap();

    // The Trollheim rocks (Agility 60).
    let mut climb = agile_login(address, players, "climbman", [2950, 3767, 0], "60", &[]).await;
    climb.send(scenery_option1(26327, 2949, 3767)).await;
    climb
        .until_pinging(Duration::from_secs(40), "up the rocks", |c| {
            stands(c, [2942, 3768, 0])
        })
        .await;
    eprintln!("climbman climbed the rocks");
    climb.writer.close(1000, "logout").await.unwrap();
    let mut low = agile_login(address, players, "climblow", [2950, 3767, 0], "59", &[]).await;
    let from = low.texts.len();
    low.send(scenery_option1(26327, 2949, 3767)).await;
    low.until_pinging(Duration::from_secs(20), "the rocks' level dialogue", |c| {
        shown(
            c,
            from,
            "You need an Agility level of at least 60 to do this.",
        )
    })
    .await;
    eprintln!("climblow was refused the rocks below Agility 60");
    low.writer.close(1000, "logout").await.unwrap();

    // The Falador wall tunnel (Agility 26).
    let mut tunnel = agile_login(address, players, "tunnelman", [2948, 3309, 0], "26", &[]).await;
    tunnel.send(scenery_option1(9309, 2948, 3310)).await;
    tunnel
        .until_pinging(Duration::from_secs(40), "through the tunnel", |c| {
            stands(c, [2948, 3313, 0])
        })
        .await;
    tunnel.pump(Duration::from_millis(1500)).await;
    eprintln!(
        "tunnelman crawled through the tunnel to {:?}",
        tunnel.position()
    );
    tunnel.writer.close(1000, "logout").await.unwrap();

    // Morytania's bars need Priest in Peril.
    let mut low = agile_login(address, players, "squeezelow", [3424, 3476, 0], "99", &[]).await;
    let from = low.texts.len();
    low.send(scenery_option1(9334, 3424, 3476)).await;
    low.until_pinging(Duration::from_secs(20), "the bars' quest dialogue", |c| {
        shown(
            c,
            from,
            "You need to have completed Priest in Peril in order to do this.",
        )
    })
    .await;
    eprintln!("squeezelow was refused the Morytania bars without Priest in Peril");
    low.writer.close(1000, "logout").await.unwrap();

    // The rope swing by the Yanille watchtower: RopeSwing's allowed nodes
    // are the empty array of its no-argument constructor, so the rope never
    // passes `nodeAllowed` and no handler takes it.
    let mut rope = agile_login(
        address,
        players,
        "ropeman",
        [2513, 3093, 0],
        "1",
        &[(0, 954, 1)],
    )
    .await;
    let from = rope.messages.len();
    rope.send(use_with_scenery(954, 0, 2327, 2512, 3092)).await;
    rope.until_pinging(Duration::from_secs(20), "the rope's unhandled use", |c| {
        said(c, from, "Nothing interesting happens.")
    })
    .await;
    rope.pump(Duration::from_millis(1500)).await;
    assert!(stands(&rope, [2513, 3093, 0]), "ropeman does not swing");
    eprintln!("ropeman's rope on the rope swing found no handler");
    rope.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// A saved character at Agility `level` with the tutorial complete (so the
/// experience is not capped at 175), logged in past the welcome screen.
async fn agile_login(
    address: std::net::SocketAddr,
    players: &std::path::Path,
    name: &str,
    at: [i32; 3],
    level: &str,
    inventory: &[(i32, i32, i32)],
) -> Client {
    agile_login_with(address, players, name, at, level, inventory, |_| {}).await
}

/// [`agile_login`] with a further edit of the save.
async fn agile_login_with(
    address: std::net::SocketAddr,
    players: &std::path::Path,
    name: &str,
    at: [i32; 3],
    level: &str,
    inventory: &[(i32, i32, i32)],
    more: impl FnOnce(&mut Value),
) -> Client {
    write_save_with(players, "traceone", name, at, inventory, |save| {
        more(save);
        save["skills"][16]["static"] = Value::String(level.into());
        save["skills"][16]["dynamic"] = Value::String(level.into());
        save["skills"][16]["experience"] = Value::String("0.0".into());
        save.as_object_mut()
            .unwrap()
            .entry("attributes")
            .or_insert_with(|| Value::Array(vec![]))
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({"key": "tutorial:complete", "type": "bool", "value": true}));
    });
    let (code, client) = Client::login(address, name).await;
    assert_eq!(code, 2, "{name}'s login");
    let mut client = client.unwrap();
    client
        .until(Duration::from_secs(10), "the agility player's lobby", |c| {
            c.base.is_some() && c.frames.iter().any(|f| f.opcode == 164)
        })
        .await;
    client.send(button(378, 140)).await;
    client
        .until(
            Duration::from_secs(10),
            "the agility player's rebuild",
            |c| c.base.is_some() && !c.updates.is_empty(),
        )
        .await;
    client
}

/// Whether the client stands on `to`.
fn stands(c: &Client, to: [i32; 3]) -> bool {
    c.base.is_some() && {
        let [x, y, _] = c.position();
        [x, y, c.players.plane] == to
    }
}

/// The agility experience the client was last told (whole points).
fn agility_xp(c: &Client) -> Option<i32> {
    c.skills.get(&16).map(|s| s.1)
}

/// WildernessCourse, a lap at Agility 99 (which never fails): the
/// entrance gate 2309 from the south (its autowalk, the ridge walk and the
/// far gate's autowalk at the pulse's sixteenth tick), the pipe 2288 (its
/// two delayed forceWalks and the instant WILDY_TELEPORT between them), the
/// rope swing 2283, the stepping stones 37704 (the queued script's six
/// hops), the log 2297 and the rocks 2328, whose last forceWalk flags the
/// fifth obstacle and pays the lap's 499. A player at Agility 51 is refused
/// the gate.
async fn wilderness_course_part(address: std::net::SocketAddr, players: &std::path::Path) {
    let said =
        |c: &Client, from: usize, line: &str| c.messages[from..].iter().any(|(_, m)| m == line);
    let mut run = agile_login(address, players, "wildrun", [2998, 3916, 0], "99", &[]).await;
    let from = run.messages.len();
    run.send(scenery_option1(2309, 2998, 3917)).await;
    run.until_pinging(Duration::from_secs(40), "over the ridge", |c| {
        said(c, from, "You skillfully balance across the ridge...") && c.position()[1] >= 3931
    })
    .await;
    run.pump(Duration::from_millis(3000)).await;
    eprintln!("wildrun crossed the ridge to {:?}", run.position());
    assert_eq!(agility_xp(&run), Some(15), "the ridge's 15 experience");
    run.send(scenery_option1(2288, 3004, 3938)).await;
    run.until_pinging(Duration::from_secs(40), "through the pipe", |c| {
        stands(c, [3004, 3950, 0]) && agility_xp(c) == Some(27)
    })
    .await;
    run.pump(Duration::from_millis(1500)).await;
    run.send(scenery_option1(2283, 3005, 3952)).await;
    run.until_pinging(Duration::from_secs(40), "over the rope swing", |c| {
        stands(c, [3005, 3958, 0]) && said(c, from, "You skillfully swing across.")
    })
    .await;
    run.pump(Duration::from_millis(1500)).await;
    run.send(scenery_option1(37704, 3001, 3960)).await;
    run.until_pinging(Duration::from_secs(40), "over the stepping stones", |c| {
        stands(c, [2996, 3960, 0])
            && said(
                c,
                from,
                "You carefully start crossing the stepping stones...",
            )
    })
    .await;
    run.pump(Duration::from_millis(1500)).await;
    run.send(scenery_option1(2297, 3001, 3945)).await;
    run.until_pinging(Duration::from_secs(40), "across the log", |c| {
        stands(c, [2994, 3945, 0]) && said(c, from, "You skillfully edge across the gap.")
    })
    .await;
    run.pump(Duration::from_millis(1500)).await;
    assert_eq!(
        agility_xp(&run),
        Some(87),
        "the course's experience before the rocks (87.5)"
    );
    run.send(scenery_option1(2328, 2994, 3936)).await;
    run.until_pinging(Duration::from_secs(40), "up the rocks", |c| {
        stands(c, [2994, 3933, 0]) && said(c, from, "You reach the top.")
    })
    .await;
    run.pump(Duration::from_millis(1500)).await;
    assert_eq!(agility_xp(&run), Some(586), "a lap's experience (586.5)");
    eprintln!("wildrun ran a lap of the Wilderness course");
    run.writer.close(1000, "logout").await.unwrap();

    let mut low = agile_login(address, players, "wildlow", [2998, 3916, 0], "51", &[]).await;
    let from = low.texts.len();
    low.send(scenery_option1(2309, 2998, 3917)).await;
    low.until_pinging(Duration::from_secs(20), "the gate's level dialogue", |c| {
        let joined: Vec<&str> = c.texts[from..].iter().map(|(_, _, t)| t.as_str()).collect();
        joined
            .join(" ")
            .contains("You need an Agility level of at least 52 to enter.")
    })
    .await;
    low.pump(Duration::from_millis(1500)).await;
    assert!(
        stands(&low, [2998, 3916, 0]),
        "wildlow stays south of the gate"
    );
    eprintln!("wildlow was refused the Wilderness course gate below Agility 52");
    low.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The studded and snakeskin armour part of the gather scenario.
async fn armour_part(address: std::net::SocketAddr, players: &std::path::Path) {
    let said =
        |c: &Client, from: usize, line: &str| c.messages[from..].iter().any(|(_, m)| m == line);
    let amount = |c: &Client, id: i32| -> i32 {
        c.containers
            .get(&93)
            .map(|slots| {
                slots
                    .values()
                    .filter(|(item, _)| *item == id)
                    .map(|(_, amount)| *amount)
                    .sum()
            })
            .unwrap_or(0)
    };
    // A needle, thread, three steel studs, leather chaps, two leather
    // bodies and six snakeskins, at Crafting 53.
    let start = [3222, 3218, 0];
    let mut inventory = vec![
        (0, 1733, 1),
        (1, 1734, 2),
        (2, 2370, 1),
        (3, 1095, 1),
        (4, 1129, 1),
        (5, 1129, 1),
    ];
    inventory.extend((6..12).map(|slot| (slot, 6289, 1)));
    // Steel studs do not stack.
    inventory.extend([(12, 2370, 1), (13, 2370, 1)]);
    write_save_with(players, "traceone", "studman", start, &inventory, |save| {
        save["skills"][12]["static"] = Value::String("53".into());
        save["skills"][12]["dynamic"] = Value::String("53".into());
        // The experience stays under the 175 an unfinished tutorial caps it at.
        save["skills"][12]["experience"] = Value::String("0.0".into());
    });
    let (code, studs) = Client::login(address, "studman").await;
    assert_eq!(code, 2, "studman's login");
    let mut studs = studs.unwrap();
    studs
        .until(Duration::from_secs(10), "studman's rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    let from = studs.messages.len();

    // Studs on the one pair of chaps: no dialogue, the pulse starts.
    studs.send(use_item_on_item(2370, 2, 1095, 3)).await;
    studs
        .until_pinging(Duration::from_secs(30), "the studded chaps", |c| {
            amount(c, 1097) == 1
                && said(c, from, "You use the studs with the leather chaps.")
                && said(c, from, "You make a studded chaps.")
        })
        .await;
    // Studs on one of two bodies: the one-option chatbox (309), whose
    // "Make 1" (button 5) is child 6. The studded chaps took the first
    // studs' slot.
    let texts = studs.texts.len();
    studs.send(use_item_on_item(2370, 12, 1129, 4)).await;
    studs
        .until_pinging(
            Duration::from_secs(20),
            "the studded body's dialogue",
            |c| {
                c.texts[texts..]
                    .iter()
                    .any(|(_, at, t)| *at == (309 << 16 | 6) && t.contains("Studded body"))
            },
        )
        .await;
    studs.send(continue_option(309, 6)).await;
    studs
        .until_pinging(Duration::from_secs(30), "the studded body", |c| {
            amount(c, 1133) == 1 && said(c, from, "You make a studded body.")
        })
        .await;

    // The needle on a snakeskin: the packet handler makes the higher id
    // (the snakeskin) the used item, so SnakeSkinPlugin's five-option
    // chatbox (306) opens with its labels; the bandana's "Make 1" (button
    // 17) is child 18.
    let texts = studs.texts.len();
    studs.send(use_item_on_item(1733, 0, 6289, 6)).await;
    studs
        .until_pinging(Duration::from_secs(20), "the snakeskin dialogue", |c| {
            c.texts[texts..]
                .iter()
                .any(|(_, at, t)| *at == (306 << 16 | 18) && t.ends_with("Bandana"))
        })
        .await;
    studs.send(continue_option(306, 18)).await;
    studs
        .until_pinging(Duration::from_secs(30), "a snakeskin bandana", |c| {
            amount(c, 6326) == 1
        })
        .await;
    studs.pump(Duration::from_secs(2)).await;
    assert_eq!(
        (
            amount(&studs, 2370),
            amount(&studs, 1095),
            amount(&studs, 1129),
            amount(&studs, 6289),
            amount(&studs, 1734),
            studs.skills.get(&12).map(|s| s.1)
        ),
        (1, 0, 1, 1, 2, Some(127)),
        "two studs, the chaps, a body and five snakeskins used for 42, 40 and 45 experience"
    );
    eprintln!("studman studded chaps and a body and made a snakeskin bandana");
    studs.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The light sources and snelms part of the gather scenario.
async fn lights_part(address: std::net::SocketAddr, players: &std::path::Path) {
    let said =
        |c: &Client, from: usize, line: &str| c.messages[from..].iter().any(|(_, m)| m == line);
    let slot_of = |c: &Client, id: i32| -> Option<i32> {
        c.containers.get(&93).and_then(|slots| {
            slots
                .iter()
                .find(|(_, (item, _))| *item == id)
                .map(|(slot, _)| *slot)
        })
    };
    // A tinderbox, an empty candle lantern, a candle, a chisel, a blamish
    // myre shell and bones, at Crafting 20 and Firemaking 4.
    let start = [3222, 3218, 0];
    let inventory = [
        (0, 590, 1),
        (1, 4527, 1),
        (2, 36, 1),
        (3, 1755, 1),
        (4, 3345, 1),
        (5, 526, 1),
    ];
    write_save_with(players, "traceone", "lightman", start, &inventory, |save| {
        for (skill, level) in [(11, "4"), (12, "20")] {
            save["skills"][skill]["static"] = Value::String(level.into());
            save["skills"][skill]["dynamic"] = Value::String(level.into());
            save["skills"][skill]["experience"] = Value::String("0.0".into());
        }
    });
    let (code, light) = Client::login(address, "lightman").await;
    assert_eq!(code, 2, "lightman's login");
    let mut light = light.unwrap();
    light
        .until(Duration::from_secs(10), "lightman's rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    let from = light.messages.len();

    // The candle on the empty lantern: the packet handler makes the lantern
    // (the higher id) the used item, so LanternCrafting fills it.
    light.send(use_item_on_item(36, 2, 4527, 1)).await;
    light
        .until_pinging(Duration::from_secs(20), "the filled lantern", |c| {
            slot_of(c, 4529).is_some()
                && slot_of(c, 36).is_none()
                && said(c, from, "You place the unlit candle inside the lantern.")
        })
        .await;
    // The tinderbox on it: LightSourceLighter lights it.
    let lantern = slot_of(&light, 4529).unwrap();
    light.send(use_item_on_item(590, 0, 4529, lantern)).await;
    light
        .until_pinging(Duration::from_secs(20), "the lit lantern", |c| {
            slot_of(c, 4531).is_some() && slot_of(c, 4529).is_none()
        })
        .await;
    // Its second option, Extinguish: LightSourceExtinguisher puts it out.
    let lantern = slot_of(&light, 4531).unwrap();
    light.send(item_option2(4531, lantern)).await;
    light
        .until_pinging(Duration::from_secs(20), "the extinguished lantern", |c| {
            slot_of(c, 4529).is_some() && slot_of(c, 4531).is_none()
        })
        .await;

    // The chisel on the shell, and at once the shell switched with the
    // bones: SnelmCraftPulse runs a tick later and replaces the shell's slot
    // as it is then (`node.slot`), not the slot it was used from.
    light.send(use_item_on_item(1755, 3, 3345, 4)).await;
    light.send(slot_switch(4, 5)).await;
    light
        .until_pinging(Duration::from_secs(20), "the myre snelm", |c| {
            slot_of(c, 3327) == Some(5) && said(c, from, "You craft the shell into a helmet.")
        })
        .await;
    light.pump(Duration::from_secs(2)).await;
    assert_eq!(
        (
            slot_of(&light, 590),
            slot_of(&light, 1755),
            slot_of(&light, 3345),
            slot_of(&light, 526),
            light.skills.get(&12).map(|s| s.1)
        ),
        (Some(0), Some(3), None, Some(4), Some(32)),
        "the tools and the bones kept, the moved shell made into a snelm for 32.5 experience"
    );
    eprintln!("lightman filled, lit and put out a candle lantern and made a myre snelm");
    light.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The crafting wares part of the gather scenario.
async fn wares_part(address: std::net::SocketAddr, players: &std::path::Path) {
    let said =
        |c: &Client, from: usize, line: &str| c.messages[from..].iter().any(|(_, m)| m == line);
    let count = |c: &Client, from: usize, line: &str| {
        c.messages[from..].iter().filter(|(_, m)| m == line).count()
    };
    let amount = |c: &Client, id: i32| -> i32 {
        c.containers
            .get(&93)
            .map(|slots| {
                slots
                    .values()
                    .filter(|(item, _)| *item == id)
                    .map(|(_, amount)| *amount)
                    .sum()
            })
            .unwrap_or(0)
    };
    let slot_of = |c: &Client, id: i32| -> i32 {
        c.containers[&93]
            .iter()
            .filter(|(_, (item, _))| *item == id)
            .map(|(slot, _)| *slot)
            .min()
            .expect("the item's slot")
    };
    let shown = |c: &Client, from: usize, pointer: i32, what: &str| {
        c.texts[from..]
            .iter()
            .any(|(_, at, t)| *at == pointer && t.contains(what))
    };
    // GlassMakeListener and GlassCraftingListener: two heaps of soda ash and
    // two buckets of sand at the Al Kharid furnace 11666, then the pipe.
    let start = [3274, 3187, 0];
    let inventory = [
        (0, 1781, 1),
        (1, 1781, 1),
        (2, 1783, 1),
        (3, 1783, 1),
        (4, 1785, 1),
    ];
    write_save_with(players, "traceone", "glassman", start, &inventory, |save| {
        save["skills"][12]["static"] = Value::String("10".into());
        save["skills"][12]["dynamic"] = Value::String("10".into());
        // The experience stays under the 175 an unfinished tutorial caps it at.
        save["skills"][12]["experience"] = Value::String("0.0".into());
    });
    let (code, glass) = Client::login(address, "glassman").await;
    assert_eq!(code, 2, "glassman's login");
    let mut glass = glass.unwrap();
    glass
        .until(Duration::from_secs(10), "glassman's rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    let from = glass.messages.len();

    // Soda ash on the furnace: the dialogue, and "All" makes two.
    let texts = glass.texts.len();
    glass
        .send(use_with_scenery(1781, 0, 11666, 3272, 3185))
        .await;
    glass
        .until_pinging(Duration::from_secs(20), "the molten glass dialogue", |c| {
            shown(c, texts, (309 << 16) | 6, "olten")
        })
        .await;
    glass.send(continue_option(309, 3)).await;
    glass
        .until_pinging(Duration::from_secs(30), "two molten glass", |c| {
            amount(c, 1775) == 2
        })
        .await;
    glass.pump(Duration::from_secs(3)).await;
    assert_eq!(
        (
            amount(&glass, 1781),
            amount(&glass, 1783),
            amount(&glass, 1925),
            count(
                &glass,
                from,
                "You heat the sand and soda ash in the furnace to make glass."
            )
        ),
        (0, 0, 2, 2),
        "the ash and the sand are used and the buckets are back"
    );
    assert_eq!(
        glass.skills.get(&12).map(|s| s.1),
        Some(40),
        "two molten glass are 40 experience"
    );

    // The pipe on the molten glass: the interface. A vial needs Crafting 33.
    let opened = glass.opened.len();
    let (pipe, molten) = (slot_of(&glass, 1785), slot_of(&glass, 1775));
    glass.send(use_item_on_item(1785, pipe, 1775, molten)).await;
    glass
        .until_pinging(Duration::from_secs(20), "the glassblowing interface", |c| {
            c.opened[opened..].iter().any(|(_, id)| *id == 542)
        })
        .await;
    glass.send(button(542, 38)).await;
    glass
        .until_pinging(Duration::from_secs(20), "the vial's refusal", |c| {
            said(c, from, "You need a Crafting level of 33 to make this.")
        })
        .await;
    // "Make All" (opcode 124) of the beer glass (button 40).
    glass.send(if_button(124, 542, 40, -1)).await;
    glass
        .until_pinging(Duration::from_secs(40), "two beer glasses", |c| {
            amount(c, 1919) == 2
        })
        .await;
    glass.pump(Duration::from_secs(3)).await;
    assert_eq!(
        (
            amount(&glass, 1775),
            amount(&glass, 1785),
            count(&glass, from, "You make a beer glass.")
        ),
        (0, 1, 2),
        "both molten glass are blown and the pipe stays"
    );
    assert_eq!(
        glass.skills.get(&12).map(|s| s.1),
        Some(75),
        "two beer glasses are 35 experience"
    );
    eprintln!("glassman made two molten glass at the furnace and blew two beer glasses");
    glass.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // SpikyVambraces and BattlestaffListener, at Crafting 54.
    let start = [3222, 3218, 0];
    let inventory = [
        (0, 10113, 1),
        (1, 1063, 1),
        (2, 571, 1),
        (3, 571, 1),
        (4, 1391, 1),
        (5, 1391, 1),
    ];
    write_save_with(players, "traceone", "staffman", start, &inventory, |save| {
        save["skills"][12]["static"] = Value::String("54".into());
        save["skills"][12]["dynamic"] = Value::String("54".into());
        save["skills"][12]["experience"] = Value::String("0.0".into());
    });
    let (code, staff) = Client::login(address, "staffman").await;
    assert_eq!(code, 2, "staffman's login");
    let mut staff = staff.unwrap();
    staff
        .until(Duration::from_secs(10), "staffman's rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    let from = staff.messages.len();
    staff.send(use_item_on_item(10113, 0, 1063, 1)).await;
    staff
        .until_pinging(Duration::from_secs(20), "the spiky vambraces", |c| {
            amount(c, 10077) == 1
                && said(
                    c,
                    from,
                    "You carefully attach the sharp claws to the leather vambraces.",
                )
        })
        .await;
    assert_eq!(
        (
            amount(&staff, 10113),
            amount(&staff, 1063),
            staff.skills.get(&12).map(|s| s.1)
        ),
        (0, 0, Some(6)),
        "the claws and the vambraces are used for 6 experience"
    );

    // A water orb on one of two battlestaves: the dialogue, and "All"
    // makes two, two ticks apart.
    let texts = staff.texts.len();
    let (orb, stick) = (slot_of(&staff, 571), slot_of(&staff, 1391));
    staff.send(use_item_on_item(571, orb, 1391, stick)).await;
    staff
        .until_pinging(Duration::from_secs(20), "the battlestaff dialogue", |c| {
            shown(c, texts, (309 << 16) | 6, "attlestaff")
        })
        .await;
    staff.send(continue_option(309, 3)).await;
    staff
        .until_pinging(Duration::from_secs(30), "two water battlestaves", |c| {
            amount(c, 1395) == 2
        })
        .await;
    staff.pump(Duration::from_secs(3)).await;
    assert_eq!(
        (amount(&staff, 571), amount(&staff, 1391)),
        (0, 0),
        "both orbs and both battlestaves are used"
    );
    // 6 and two times 100, capped at the 175 of an unfinished tutorial.
    assert_eq!(
        staff.skills.get(&12).map(|s| s.1),
        Some(175),
        "the battlestaves' experience up to the tutorial's cap"
    );
    eprintln!("staffman made spiky vambraces and two water battlestaves");
    staff.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The stall part of the gather scenario.
async fn stall_part(address: std::net::SocketAddr, players: &std::path::Path) {
    let said =
        |c: &Client, from: usize, line: &str| c.messages[from..].iter().any(|(_, m)| m == line);
    let amount = |c: &Client, id: i32| -> i32 {
        c.containers
            .get(&93)
            .map(|slots| {
                slots
                    .values()
                    .filter(|(item, _)| *item == id)
                    .map(|(_, n)| *n)
                    .sum()
            })
            .unwrap_or(0)
    };
    // ThievingOptionPlugin and StallThiefPulse: the Varrock tea stall's
    // "Steal-from" option. The third tick of the pulse hands over a cup of
    // tea and 16 experience and replaces the stall with its empty id for
    // twelve ticks; no guard 32 or 2236 stands within eight tiles.
    let stall = [3269, 3410];
    let start = [stall[0] - 1, stall[1] - 1, 0];
    write_save_with(players, "traceone", "stallman", start, &[], |save| {
        save["skills"][17]["static"] = Value::String("40".into());
        save["skills"][17]["dynamic"] = Value::String("40".into());
        // The experience stays 0: this character has not finished the
        // tutorial, which caps a skill's experience at 175.
    });
    let (code, thief) = Client::login(address, "stallman").await;
    assert_eq!(code, 2, "stallman's login");
    let mut thief = thief.unwrap();
    thief
        .until(Duration::from_secs(10), "stallman's rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    let before = thief.skills.get(&17).map(|s| s.1);
    let from = thief.messages.len();
    thief.send(scenery_option2(635, stall[0], stall[1])).await;
    thief
        .until_pinging(Duration::from_secs(15), "the attempt's message", |c| {
            said(c, from, "You attempt to steal some tea from the tea stall")
        })
        .await;
    thief
        .until_pinging(Duration::from_secs(10), "a cup of tea", |c| {
            amount(c, 712) == 1 && said(c, from, "You steal a cup of tea from the tea stall.")
        })
        .await;
    thief.pump(Duration::from_secs(1)).await;
    let after = thief.skills.get(&17).map(|s| s.1);
    assert_eq!(
        after.zip(before).map(|(a, b)| a - b),
        Some(16),
        "stallman's thieving experience"
    );
    // The stall is its empty id now: the full id is no longer on the tile,
    // so a second click finds nothing until it is restored.
    let from = thief.messages.len();
    thief.send(scenery_option2(635, stall[0], stall[1])).await;
    thief.pump(Duration::from_secs(3)).await;
    assert!(
        !said(&thief, from, "You attempt to steal"),
        "the emptied stall was stolen from"
    );
    // Twelve ticks after the theft the stall is back.
    thief.pump(Duration::from_secs(6)).await;
    let from = thief.messages.len();
    thief.send(scenery_option2(635, stall[0], stall[1])).await;
    thief
        .until_pinging(Duration::from_secs(10), "a second cup of tea", |c| {
            amount(c, 712) == 2 && said(c, from, "You steal a cup of tea from the tea stall.")
        })
        .await;
    eprintln!(
        "stallman stole two cups of tea from the Varrock tea stall, with the stall empty in between"
    );
    thief.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// Hunter (docs/hunter.md): the trap parts.
async fn hunter_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    bird_snare_part(address, &players).await;
    box_trap_part(address, &players).await;
    net_trap_part(address, &players).await;
    trap_bait_part(address, &players).await;
    butterfly_net_part(address, &players).await;
    impling_jar_part(address, &players).await;
    deadfall_part(address, &players).await;
    rabbit_snare_part(address, &players).await;
    ground_lay_part(address, &players).await;
    magic_box_part(address, &players).await;
    pitfall_part(address, &players).await;
    tracking_part(address, &players).await;
    falconry_part(address, &players).await;
    matthias_part(address, saves).await;
    impling_spawn_part(address, &players).await;
}

/// ImplingController (docs/hunter.md): its first tick made one low-tier
/// spawner (1024, invisible) at each LowTierOnlySpawns site; this part logs
/// in at the Isafdar site (2277,3186), where no other part goes, so the
/// spawner has not ticked (its region was inactive) and its transform time
/// (180 seconds after the boot) has passed: on its first tick
/// ImplingSpawnerBehavior turns it into a low-tier impling with the 1119
/// graphic. `implingman` (Hunter 99, a butterfly net worn, an impling jar)
/// catches it ("Catch", BNetPulse), gets the impling's jar and sees the
/// impling gone (ImplingBehavior.onDeathFinished: deregistered and cleared).
async fn impling_spawn_part(address: std::net::SocketAddr, players: &std::path::Path) {
    let name = "implingman";
    const LOW_TIER: [i32; 6] = [1028, 1029, 1030, 1031, 1032, 1033];
    write_save_with(
        players,
        "traceone",
        name,
        [2277, 3188, 0],
        &[(0, 11260, 1)],
        |save| {
            save["skills"][21]["static"] = Value::String("99".into());
            save["skills"][21]["dynamic"] = Value::String("99".into());
            save["core_data"]["equipment"] = serde_json::json!([
                {"slot": "3", "id": "10010", "amount": "1", "charge": "1000"}
            ]);
        },
    );
    let (code, hunter) = Client::login(address, name).await;
    assert_eq!(code, 2, "{name}'s login");
    let mut hunter = hunter.unwrap();
    hunter
        .until(Duration::from_secs(10), "the rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    hunter
        .until_pinging(Duration::from_secs(240), "a spawned impling", |c| {
            !nearest_npcs(c, &LOW_TIER).is_empty()
        })
        .await;
    let (_, at) = nearest_npcs(&hunter, &LOW_TIER)[0];
    eprintln!("{name} sees a low-tier impling at {at:?} (its spawner transformed)");
    let caught = "You manage to catch the impling and squeeze it into a jar.";
    let deadline = Instant::now() + Duration::from_secs(120);
    let mut from = hunter.messages.len();
    let mut tries = 0;
    while !hunter_said(&hunter, from, caught) {
        assert!(
            Instant::now() < deadline,
            "{name} caught no impling in two minutes"
        );
        if let Some((index, _)) = nearest_npcs(&hunter, &LOW_TIER).first() {
            tries += 1;
            from = hunter.messages.len();
            hunter.send(npc_option1(*index as i32)).await;
        }
        let mut ping = Instant::now();
        let until = Instant::now() + Duration::from_secs(8);
        while Instant::now() < until && !hunter_said(&hunter, from, caught) {
            assert!(!hunter.closed, "{name} was disconnected");
            hunter
                .pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
        }
    }
    let jars = [11238, 11240, 11242, 11244, 11246, 11248];
    hunter
        .until_pinging(Duration::from_secs(5), "the impling's jar", |c| {
            hunter_amount(c, 11260) == 0 && jars.iter().any(|j| hunter_amount(c, *j) == 1)
        })
        .await;
    hunter
        .until_pinging(Duration::from_secs(10), "the impling cleared", |c| {
            nearest_npcs(c, &LOW_TIER).is_empty()
        })
        .await;
    eprintln!("{name} caught the spawned impling ({tries} swing(s)) and it was cleared");
    hunter.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// MathiasFlaconryDialogue (docs/mathias-flaconry-dialogue.md): Matthias
/// (5093) hires out a falcon at Hunter 43 for 500 coins. `matthiasman`
/// (Hunter 60, 500 coins) talks to him through the greeting, "Could I have a
/// go with your bird?", the price and "Ok, that seems reasonable.": the
/// glove line, the coins gone and the falcon (10024) worn. Then
/// quick-falconry (his third option, FalconryPlugin's open(5093, null,
/// true)) finds the falcon worn ("Hello again.") and "I think I'll leave it
/// for now." hands it back.
async fn matthias_part(address: std::net::SocketAddr, saves: &std::path::Path) {
    let name = "matthiasman";
    let (mut one, npc) = near_npc(
        address,
        saves,
        name,
        [2375, 3605, 0],
        &[(0, 995, 500)],
        |save| {
            save["skills"][21]["static"] = Value::String("60".into());
            save["skills"][21]["dynamic"] = Value::String("60".into());
        },
        5093,
    )
    .await;
    let steps: [(Press, &str, i32); 12] = [
        (Press::Talk, "Hello there.", 64),
        (Press::Next, "Greetings. Can I help you at all?", 241),
        (Press::Next, "Could I have a go with your bird?", 230),
        (
            Press::Pick("Could I have a go with your bird?"),
            "Could I have a go with your bird?",
            64,
        ),
        (Press::Next, "Training falcons is a lot of work", 243),
        (Press::Next, "I have some tamer birds", 244),
        (Press::Next, "500 gold pieces sound?", 242),
        (Press::Next, "Ok, that seems reasonable.", 228),
        (
            Press::Pick("Ok, that seems reasonable."),
            "Ok, that seems reasonable.",
            64,
        ),
        (
            Press::Next,
            "The falconer gives you a large leather glove",
            211,
        ),
        (Press::Next, "Don't worry; I'll keep an eye on you", 242),
        (Press::Next, "", 0),
    ];
    for (press, expect, chatbox) in steps {
        if expect.is_empty() {
            // The last Continue: stage 99 ends the dialogue.
            let last = one.texts.last().map_or(0, |(_, p, _)| *p);
            one.send(continue_option(last >> 16, 5)).await;
            one.pump(Duration::from_secs(1)).await;
            continue;
        }
        converse(&mut one, npc, press, expect, chatbox).await;
    }
    let worn = |c: &Client| {
        c.containers
            .get(&94)
            .and_then(|slots| slots.get(&3))
            .map(|(id, _)| *id)
    };
    one.until_pinging(Duration::from_secs(10), "the falcon worn", |c| {
        worn(c) == Some(10024) && hunter_amount(c, 995) == 0
    })
    .await;
    eprintln!("{name} hired a falcon from Matthias for 500 coins");
    // Quick-falconry: the falcon worn, "Hello again.".
    let from = one.texts.len();
    one.send(npc_option(3, npc)).await;
    one.until_pinging(
        Duration::from_secs(20),
        "quick-falconry's Hello again.",
        |c| {
            c.texts[from..]
                .iter()
                .any(|(_, _, t)| t.contains("Hello again."))
        },
    )
    .await;
    for (press, expect, chatbox) in [
        (Press::Next, "Ah, you're back.", 242),
        (Press::Next, "It's certainly harder than it looks.", 64),
        (Press::Next, "Sorry, but I was talking to the falcon", 242),
        (Press::Next, "I think I'll leave it for now.", 228),
        (
            Press::Pick("I think I'll leave it for now."),
            "I think I'll leave it for now.",
            64,
        ),
        (
            Press::Next,
            "You give the falcon and glove back to Matthias.",
            210,
        ),
    ] {
        converse(&mut one, npc, press, expect, chatbox).await;
    }
    one.until_pinging(Duration::from_secs(10), "the falcon handed back", |c| {
        worn(c) != Some(10024)
    })
    .await;
    eprintln!("{name} handed the falcon back through quick-falconry");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// Falconry at Piscatoris (FalconryActivityPlugin, FalconryCatchPulse,
/// PiscFalconryListener): a player saved inside the falconry field with the
/// "falconry" attribute and the falcon (10024) worn re-enters the activity
/// at login (LoginValidationPlugin). Removing the falcon is refused inside
/// the zone ("Leave the area in order to remove your falcon."). "Catch" on
/// a spotted kebbit (5098) sends the falcon; a miss is tried again until
/// "The falcon successfully swoops down and captures the kebbit." (the
/// falconer's glove, 10023, is worn in its place), then
/// "Retrieve" on the Gyr Falcon (5094) gives spotted kebbit fur (10125),
/// bones and Hunter experience, and the falcon is worn again. Last,
/// wielding a dagger over the falcon (EquipmentContainer's swap) is refused
/// the same way and the dagger stays in the inventory.
async fn falconry_part(address: std::net::SocketAddr, players: &std::path::Path) {
    let name = "falconman";
    write_save_with(
        players,
        "traceone",
        name,
        [2375, 3590, 0],
        &[(0, 1205, 1)],
        |save| {
            save["skills"][21]["static"] = Value::String("60".into());
            save["skills"][21]["dynamic"] = Value::String("60".into());
            save["core_data"]["equipment"] = serde_json::json!([
                {"slot": "3", "id": "10024", "amount": "1", "charge": "1000"}
            ]);
            save.as_object_mut()
                .unwrap()
                .entry("attributes")
                .or_insert_with(|| Value::Array(vec![]))
                .as_array_mut()
                .unwrap()
                .push(serde_json::json!({"key": "falconry", "type": "bool", "value": true}));
        },
    );
    let (code, hunter) = Client::login(address, name).await;
    assert_eq!(code, 2, "{name}'s login");
    let mut hunter = hunter.unwrap();
    hunter
        .until(Duration::from_secs(10), "the rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    hunter.pump(Duration::from_secs(2)).await;
    let texts_since = |c: &Client, from: usize, what: &str| {
        c.texts[from..].iter().any(|(_, _, t)| t.contains(what))
    };
    // Remove (IF_ACTION 81) on the worn falcon, slot 3: refused in the zone.
    let from = hunter.texts.len();
    hunter
        .send(frame(81, &[&sa16(3), &be16(10024), &be16(28), &be16(387)]))
        .await;
    hunter
        .until_pinging(Duration::from_secs(10), "the removal refused", |c| {
            texts_since(c, from, "Leave the area in order to remove your falcon.")
        })
        .await;
    hunter.pump(Duration::from_secs(1)).await;
    let worn = |c: &Client| {
        c.containers
            .get(&94)
            .and_then(|slots| slots.get(&3))
            .map(|(id, _)| *id)
    };
    assert_eq!(worn(&hunter), Some(10024), "{name}'s falcon kept");
    let before = hunter.skills.get(&21).map(|s| s.1).unwrap_or(0);
    let caught = "The falcon successfully swoops down and captures the kebbit.";
    let deadline = Instant::now() + Duration::from_secs(240);
    let mut tries = 0;
    let mut from = hunter.messages.len();
    while !hunter_said(&hunter, from, caught) {
        assert!(
            Instant::now() < deadline,
            "no spotted kebbit was caught in four minutes"
        );
        let kebbits = nearest_npcs(&hunter, &[5098]);
        if let (Some(10024), Some((index, _))) = (worn(&hunter), kebbits.first()) {
            tries += 1;
            from = hunter.messages.len();
            hunter.send(npc_option1(*index as i32)).await;
        }
        let mut ping = Instant::now();
        let until = Instant::now() + Duration::from_secs(10);
        while Instant::now() < until && !hunter_said(&hunter, from, caught) {
            assert!(!hunter.closed, "{name} was disconnected");
            hunter
                .pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
        }
    }
    assert_eq!(
        worn(&hunter),
        Some(10023),
        "{name}'s falcon flew off the glove"
    );
    eprintln!("{name}'s falcon caught a spotted kebbit ({tries} throw(s))");
    hunter.pump(Duration::from_secs(2)).await;
    let falcons = nearest_npcs(&hunter, &[5094]);
    let (index, _) = *falcons.first().expect("the gyr falcon on the kebbit");
    let from = hunter.messages.len();
    hunter.send(npc_option1(index as i32)).await;
    hunter
        .until_pinging(Duration::from_secs(20), "the falcon retrieved", |c| {
            hunter_said(
                c,
                from,
                "You retrieve the falcon as well as the fur of the dead kebbit.",
            )
        })
        .await;
    hunter.pump(Duration::from_secs(1)).await;
    assert_eq!(
        hunter_amount(&hunter, 10125),
        1,
        "{name}'s spotted kebbit fur"
    );
    assert_eq!(hunter_amount(&hunter, 526), 1, "{name}'s bones");
    assert_eq!(worn(&hunter), Some(10024), "{name}'s falcon back");
    let after = hunter.skills.get(&21).map(|s| s.1).unwrap_or(0);
    assert!(
        after > before,
        "{name}'s hunter experience ({before} -> {after})"
    );
    eprintln!("{name} retrieved the falcon with the fur and bones ({before} -> {after} xp)");
    // Wield a bronze dagger (1205) over the falcon: EquipmentContainer's
    // replacement path fires the equipment plugin's "unequip", refused in
    // the zone. The dagger goes back to the inventory; the original's
    // rollback (`if (!containsItem(item)) add(item)`) puts the falcon back
    // into the equipment's first free slot, not necessarily the weapon's.
    let from = hunter.texts.len();
    hunter.send(item_option2(1205, 0)).await;
    hunter
        .until_pinging(Duration::from_secs(10), "the swap refused", |c| {
            texts_since(c, from, "Leave the area in order to remove your falcon.")
        })
        .await;
    hunter.pump(Duration::from_secs(1)).await;
    assert!(!hunter.closed, "{name} was disconnected by the swap");
    assert_eq!(hunter_amount(&hunter, 1205), 1, "{name}'s dagger kept");
    let falcon_worn = hunter
        .containers
        .get(&94)
        .is_some_and(|slots| slots.values().any(|(id, _)| *id == 10024));
    assert!(falcon_worn, "{name}'s falcon still in the equipment");
    eprintln!("{name}: wielding a dagger over the falcon refused in the zone");
    hunter.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// CommonKebbitEast (HunterTracking) at the Piscatoris kebbit burrows:
/// "inspect" on the burrow 19439 at 2353,3595 lays a trail (the trail
/// varbits of varp 919), then the plants and bushes along it are searched
/// until the tracks end ("It looks like something is moving around in
/// there."), and "attack" with a noose wand on the bush at the trail's end
/// catches the kebbit: common kebbit fur, bones, raw beast meat and 36
/// Hunter experience after the kebbit's animation. The trail is random, so
/// every plant ("inspect", first option) and bush ("search", first option;
/// "attack" second) on the trails is tried in turn, starting again after
/// each new track; a miss on a wrong bush only plays the miss animation.
async fn tracking_part(address: std::net::SocketAddr, players: &std::path::Path) {
    write_save_with(
        players,
        "traceone",
        "trackman",
        [2354, 3597, 0],
        &[(0, 10150, 1)],
        |_| {},
    );
    let (code, track) = Client::login(address, "trackman").await;
    assert_eq!(code, 2, "trackman's login");
    let mut track = track.unwrap();
    track
        .until(Duration::from_secs(10), "the rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    let before = track.skills.get(&21).map(|s| s.1).unwrap_or(0);
    let texts_since = |c: &Client, from: usize, what: &str| {
        c.texts[from..].iter().any(|(_, _, t)| t.contains(what))
    };
    // The burrow lays a trail: varp 919 changes.
    let mut laid = false;
    for attempt in 0..4 {
        let frame = track.frames.len();
        track.send(scenery_option(1, 19439, 2353, 3595)).await;
        let mut ping = Instant::now();
        let end = Instant::now() + Duration::from_secs(10);
        while Instant::now() < end && !laid {
            track
                .pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
            laid = varps(&track)
                .iter()
                .any(|(f, v, value)| *f >= frame && *v == 919 && *value != 0);
        }
        eprintln!("trackman's burrow inspect {attempt}: trail laid {laid}");
        if laid {
            break;
        }
    }
    assert!(laid, "trackman's trail (varp 919)");
    let plants = [
        (19359, 2358, 3599),
        (19360, 2352, 3603),
        (19361, 2358, 3603),
        (19364, 2355, 3608),
        (19365, 2351, 3608),
    ];
    let bushes = [
        (19428, 2349, 3604),
        (19428, 2354, 3609),
        (19428, 2355, 3601),
        (19428, 2357, 3607),
        (19428, 2360, 3602),
    ];
    let spots: Vec<_> = plants.iter().chain(bushes.iter()).copied().collect();
    let mut found_end = false;
    let mut tracks = 0;
    'rounds: for _ in 0..8 {
        for &(id, x, y) in &spots {
            let from = track.texts.len();
            track.send(scenery_option(1, id, x, y)).await;
            let mut ping = Instant::now();
            let end = Instant::now() + Duration::from_secs(12);
            let mut said = None;
            while Instant::now() < end && said.is_none() {
                track
                    .pump_pinging(&mut ping, Duration::from_millis(200))
                    .await;
                for line in [
                    "You discover some tracks nearby.",
                    "It looks like something is moving around in there.",
                    "You search but find nothing of interest.",
                ] {
                    if texts_since(&track, from, line) {
                        said = Some(line);
                    }
                }
            }
            eprintln!("trackman searched {id} at {x},{y}: {said:?}");
            match said {
                Some("You discover some tracks nearby.") => {
                    tracks += 1;
                    continue 'rounds;
                }
                Some("It looks like something is moving around in there.") => {
                    found_end = true;
                    break 'rounds;
                }
                _ => {}
            }
        }
    }
    assert!(
        found_end,
        "trackman followed the trail to its end ({tracks} tracks)"
    );
    // "attack" the bushes until the kebbit is caught.
    let mut caught = false;
    for &(id, x, y) in &bushes {
        track.send(scenery_option(2, id, x, y)).await;
        let mut ping = Instant::now();
        let end = Instant::now() + Duration::from_secs(12);
        while Instant::now() < end && !caught {
            track
                .pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
            caught = hunter_amount(&track, 10121) == 1;
        }
        eprintln!("trackman attacked the bush at {x},{y}: caught {caught}");
        if caught {
            break;
        }
    }
    assert!(caught, "trackman's common kebbit fur");
    track.pump(Duration::from_secs(1)).await;
    assert_eq!(hunter_amount(&track, 526), 1, "trackman's bones");
    assert_eq!(hunter_amount(&track, 9986), 1, "trackman's raw beast meat");
    let after = track.skills.get(&21).map(|s| s.1).unwrap_or(0);
    assert!(
        after > before,
        "trackman's hunter experience ({before} -> {after})"
    );
    eprintln!(
        "trackman tracked and caught a common kebbit ({tracks} tracks, {before} -> {after} xp)"
    );
    track.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// PitfallListeners at the two graahk pits at 2766,3010 (scenery 19264,
/// varbit 2969) and 2762,3005 (19265, varbit 2970), beside the horned
/// graahk 5105 that spawns at 2766,3013: "trap" with a knife and logs
/// spikes each pit (a log each), "tease" with the teasing stick sets the
/// graahk on the player, and "jump" carries the player over a pit
/// (ForceMovement, three tiles). The graahk follows the jump with
/// getSkillSuccessChance(50, 100, 99), about two in five: a miss lands it
/// beside the player and it will not take the same pit next, so the part
/// alternates the pits until a varp change shows a pit caught (state 3).
/// "dismantle" on the caught graahk's pit gives big bones, a graahk fur
/// (good or tatty), Hunter experience and "You've caught a horned graahk!".
async fn pitfall_part(address: std::net::SocketAddr, players: &std::path::Path) {
    let pits = [(19264, 2766, 3010), (19265, 2762, 3005)];
    write_save_with(
        players,
        "traceone",
        "pitman",
        [2767, 3012, 0],
        &[(0, 946, 1), (1, 1511, 1), (2, 1511, 1), (3, 10029, 1)],
        |save| {
            save["skills"][21]["static"] = Value::String("99".into());
            save["skills"][21]["dynamic"] = Value::String("99".into());
            // Hitpoints 99: the graahk's hits are survived.
            save["skills"][3]["static"] = Value::String("99".into());
            save["skills"][3]["dynamic"] = Value::String("99".into());
        },
    );
    let (code, pit) = Client::login(address, "pitman").await;
    assert_eq!(code, 2, "pitman's login");
    let mut pit = pit.unwrap();
    pit.until(Duration::from_secs(10), "the rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let before = pit.skills.get(&21).map(|s| s.1).unwrap_or(0);
    // "trap" both pits: a log each (the knife is kept), and the pit's varp.
    let mut pit_varps = vec![];
    for (n, (id, x, y)) in pits.iter().enumerate() {
        let frame = pit.frames.len();
        pit.send(scenery_option(PITFALL_TRAP, *id, *x, *y)).await;
        pit.until_pinging(Duration::from_secs(15), "a pit trapped", |c| {
            hunter_amount(c, 1511) == 1 - n as i32 && hunter_amount(c, 946) == 1
        })
        .await;
        pit.pump(Duration::from_secs(1)).await;
        let set = varps(&pit).into_iter().rev().find(|(f, _, _)| *f >= frame);
        let (_, varp, _) = set.expect("the trapped pit's varp");
        pit_varps.push(varp);
    }
    // "tease" the graahk.
    let graahk = |c: &Client| {
        c.npcs
            .actors
            .iter()
            .filter(|(_, n)| n.type_id == 5105)
            .min_by_key(|(i, _)| {
                npc_tile(c, **i).map_or(i32::MAX, |t| chebyshev(t, [2766, 3013, 0]))
            })
            .map(|(i, _)| *i as i32)
    };
    pit.until(Duration::from_secs(15), "a horned graahk", |c| {
        graahk(c).is_some()
    })
    .await;
    let index = graahk(&pit).unwrap();
    // The tease runs on arrival beside the wandering graahk: asked again
    // until the graahk turns on pitman (its face-entity mask or its attack
    // animation, 5228).
    let mut teased = false;
    for attempt in 0..6 {
        let masks = pit.npc_masks.len();
        pit.send(npc_option(PITFALL_TEASE, index)).await;
        let mut ping = Instant::now();
        let end = Instant::now() + Duration::from_secs(8);
        while Instant::now() < end && !teased {
            pit.pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
            teased = pit.npc_masks[masks..].iter().any(|(i, m)| {
                *i == index as usize
                    && (m.face_entity.is_some_and(|e| e != 65535 && e != -1)
                        || m.animation.is_some_and(|[a, _]| a == 5228))
            });
        }
        eprintln!(
            "pitman's tease {attempt}: {teased}, pitman at {:?}, the graahk at {:?}",
            pit.position(),
            npc_tile(&pit, index as usize)
        );
        if teased {
            break;
        }
    }
    assert!(teased, "the graahk teased");
    // "jump" until the graahk falls into a pit. The graahk walks with the
    // NPCs' dumb pathfinder, so a pit between it and pitman can hold it
    // back: each attempt walks pitman to the jump spot nearest the graahk
    // (not of the pit it last missed, which it will not take twice), waits
    // for it to follow within three tiles (the original's `getDistance <
    // 3.0`), teases it again if it wandered off or did not follow, and
    // jumps.
    let mut caught = None;
    let mut missed: Option<usize> = None;
    let euclid =
        |a: [i32; 3], b: [i32; 3]| (((a[0] - b[0]).pow(2) + (a[1] - b[1]).pow(2)) as f64).sqrt();
    for attempt in 0..16 {
        let Some(g) = npc_tile(&pit, index as usize) else {
            pit.pump(Duration::from_secs(1)).await;
            continue;
        };
        let mut spots = vec![];
        for (n, &(_, x, y)) in pits.iter().enumerate() {
            if missed == Some(n) {
                continue;
            }
            for spot in [
                [x, y - 1, 0],
                [x + 1, y - 1, 0],
                [x, y + 2, 0],
                [x + 1, y + 2, 0],
            ] {
                spots.push((n, spot));
            }
        }
        let (n, spot) = *spots
            .iter()
            .min_by(|a, b| euclid(a.1, g).total_cmp(&euclid(b.1, g)))
            .unwrap();
        if euclid(spot, g) > 8.0 {
            // The graahk has wandered: tease it again (pitman walks to it).
            eprintln!("pitman's attempt {attempt}: the graahk at {g:?} is far, teased again");
            pit.send(npc_option(PITFALL_TEASE, index)).await;
            pit.pump_pinging(&mut Instant::now(), Duration::from_secs(4))
                .await;
            continue;
        }
        pit.send(actions::worldspace_walk(spot[0], spot[1], false))
            .await;
        track_walk(&mut pit, Duration::from_secs(10), spot).await;
        let mut ping = Instant::now();
        let end = Instant::now() + Duration::from_secs(10);
        while Instant::now() < end
            && npc_tile(&pit, index as usize).is_none_or(|t| euclid(t, pit.position()) >= 3.0)
        {
            pit.pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
        }
        if pit.position() != spot
            || npc_tile(&pit, index as usize).is_none_or(|t| euclid(t, spot) >= 3.0)
        {
            eprintln!(
                "pitman's attempt {attempt}: at {:?} for {spot:?}, the graahk at {:?} did not \
                 follow, teased again",
                pit.position(),
                npc_tile(&pit, index as usize)
            );
            pit.send(npc_option(PITFALL_TEASE, index)).await;
            pit.pump_pinging(&mut Instant::now(), Duration::from_secs(4))
                .await;
            continue;
        }
        let (id, x, y) = pits[n];
        let frame = pit.frames.len();
        let masks = pit.npc_masks.len();
        pit.send(scenery_option(PITFALL_JUMP, id, x, y)).await;
        let end = Instant::now() + Duration::from_secs(6);
        while Instant::now() < end {
            pit.pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
            if varps(&pit)
                .iter()
                .any(|(f, v, _)| *f >= frame && pit_varps.contains(v))
            {
                caught = Some((id, x, y));
                break;
            }
        }
        let leapt = pit.npc_masks[masks..]
            .iter()
            .any(|(i, m)| *i == index as usize && m.animation.is_some_and(|[a, _]| a == 5232));
        if leapt {
            missed = Some(n);
        }
        eprintln!(
            "pitman's jump {attempt} from {spot:?} over {x},{y} (the graahk at {g:?}): {}",
            if caught.is_some() {
                "the graahk fell in"
            } else if leapt {
                "the graahk leapt over"
            } else {
                "no catch"
            }
        );
        if caught.is_some() {
            break;
        }
    }
    let (id, x, y) = caught.expect("a graahk caught in sixteen attempts");
    // "dismantle" the caught graahk, once the jump's ForceMovement has
    // unlocked pitman (a locked player's interaction is dropped).
    pit.pump(Duration::from_secs(3)).await;
    let from = pit.messages.len();
    pit.send(scenery_option(PITFALL_DISMANTLE, id, x, y)).await;
    pit.until_pinging(Duration::from_secs(15), "the graahk looted", |c| {
        hunter_said(c, from, "You've caught a horned graahk!")
    })
    .await;
    pit.pump(Duration::from_secs(1)).await;
    assert_eq!(hunter_amount(&pit, 532), 1, "pitman's big bones");
    assert_eq!(
        hunter_amount(&pit, 10099) + hunter_amount(&pit, 10097),
        1,
        "pitman's graahk fur"
    );
    let after = pit.skills.get(&21).map(|s| s.1).unwrap_or(0);
    assert!(
        after > before,
        "pitman's hunter experience ({before} -> {after})"
    );
    eprintln!("pitman trapped, teased, jumped and looted a horned graahk ({before} -> {after} xp)");
    pit.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}
/// The options' indices in the cache definitions: 19227 "Trap" (third),
/// 19228 "Jump" (first), 19231 "Dismantle" (second) and the graahk's
/// "Tease" (first).
const PITFALL_TRAP: i32 = 3;
const PITFALL_JUMP: i32 = 1;
const PITFALL_DISMANTLE: i32 = 2;
const PITFALL_TEASE: i32 = 1;

fn hunter_amount(c: &Client, id: i32) -> i32 {
    c.containers
        .get(&93)
        .map(|slots| {
            slots
                .values()
                .filter(|(item, _)| *item == id)
                .map(|(_, n)| *n)
                .sum()
        })
        .unwrap_or(0)
}
fn hunter_said(c: &Client, from: usize, line: &str) -> bool {
    c.messages[from..].iter().any(|(_, m)| m == line)
}
fn hunter_added(c: &Client, from: usize, at: [i32; 3], id: i32) -> bool {
    c.locs
        .iter()
        .any(|(n, add, xy, _, i)| *n >= from && *add && *xy == [at[0], at[1]] && *i == id)
}

/// HuntingItemUseWithHandler: a banana (bait) and a lit torch (594) used on
/// the player's own box trap in Lumbridge are refused as in the original
/// (its owner test is not negated): "This isn't your trap!", and the bait
/// is kept.
async fn trap_bait_part(address: std::net::SocketAddr, players: &std::path::Path) {
    let at = [3221, 3218, 0];
    let mut hunter = hunter_login(
        address,
        players,
        "baitman",
        at,
        &[(0, 10008, 1), (1, 1963, 1), (2, 594, 1)],
    )
    .await;
    let (frame, from) = (hunter.frames.len(), hunter.messages.len());
    hunter.send(item_option1(10008, 0)).await;
    hunter
        .until_pinging(Duration::from_secs(10), "the box trap laid", |c| {
            hunter_said(c, from, "You begin setting up the trap.")
                && hunter_added(c, frame, at, 19187)
        })
        .await;
    hunter.pump(Duration::from_secs(2)).await;
    for (item, slot) in [(1963, 1), (594, 2)] {
        let from = hunter.messages.len();
        hunter
            .send(use_with_scenery(item, slot, 19187, at[0], at[1]))
            .await;
        hunter
            .until_pinging(Duration::from_secs(10), "the trap refused", |c| {
                hunter_said(c, from, "This isn't your trap!")
            })
            .await;
        assert_eq!(hunter_amount(&hunter, item), 1, "{item} kept");
    }
    eprintln!("baitman's bait and torch on his own box trap were refused");
    hunter.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// HunterNetPlugin's "catch" on a ruby harvest (5085) in the Piscatoris
/// hunter area, wielding a butterfly net (10010) with a butterfly jar
/// (10012): BNetPulse's swing, the jar for a ruby harvest jar (10020), 24
/// Hunter experience and "You manage to catch the butterfly."; a miss or a
/// butterfly that has gone is tried again. Then HunterItemPlugin's
/// "release" of the jar gives the butterfly jar back.
async fn butterfly_net_part(address: std::net::SocketAddr, players: &std::path::Path) {
    let name = "netcatcher";
    write_save_with(
        players,
        "traceone",
        name,
        [2320, 3536, 0],
        &[(0, 10012, 1)],
        |save| {
            save["skills"][21]["static"] = Value::String("99".into());
            save["skills"][21]["dynamic"] = Value::String("99".into());
            save["core_data"]["equipment"] = serde_json::json!([
                {"slot": "3", "id": "10010", "amount": "1", "charge": "1000"}
            ]);
        },
    );
    let (code, hunter) = Client::login(address, name).await;
    assert_eq!(code, 2, "{name}'s login");
    let mut hunter = hunter.unwrap();
    hunter
        .until(Duration::from_secs(10), "the rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    let before = hunter.skills.get(&21).map(|s| s.1);
    let caught = "You manage to catch the butterfly.";
    let deadline = Instant::now() + Duration::from_secs(240);
    let mut tries = 0;
    let mut from = hunter.messages.len();
    while !hunter_said(&hunter, from, caught) {
        assert!(
            Instant::now() < deadline,
            "no ruby harvest was caught in four minutes"
        );
        let butterflies = nearest_npcs(&hunter, &[5085]);
        if let Some((index, _)) = butterflies.first() {
            tries += 1;
            from = hunter.messages.len();
            hunter.send(npc_option1(*index as i32)).await;
        }
        let mut ping = Instant::now();
        let until = Instant::now() + Duration::from_secs(8);
        while Instant::now() < until && !hunter_said(&hunter, from, caught) {
            assert!(!hunter.closed, "{name} was disconnected");
            hunter
                .pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
        }
    }
    hunter
        .until_pinging(Duration::from_secs(5), "the ruby harvest jar", |c| {
            hunter_amount(c, 10020) == 1 && hunter_amount(c, 10012) == 0
        })
        .await;
    hunter.pump(Duration::from_secs(1)).await;
    let after = hunter.skills.get(&21).map(|s| s.1);
    assert_eq!(
        after.zip(before).map(|(a, b)| a - b),
        Some(24),
        "{name}'s hunter experience"
    );
    eprintln!("{name} caught a ruby harvest with a butterfly net ({tries} swing(s)) for 24 xp");
    // "Release" is the ruby harvest's fourth inventory option.
    let slot = hunter.slot_of(93, 10020).expect("the ruby harvest jar");
    hunter.send(item_option4(10020, slot)).await;
    hunter
        .until_pinging(Duration::from_secs(10), "the butterfly released", |c| {
            hunter_amount(c, 10020) == 0 && hunter_amount(c, 10012) == 1
        })
        .await;
    eprintln!("{name} released the ruby harvest and kept the butterfly jar");
    hunter.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// ImplingJarListener's "loot" on baby impling jars (11238) in Lumbridge:
/// a jar is opened for the table's roll and the impling jar (11260). A
/// roll of nothing (the table's empty slot, or the easy clue slot with no
/// clue scrolls registered) keeps the jar: InteractionListeners.run
/// answers true whatever the listener returns, so HunterItemPlugin's
/// "loot" is not reached. Up to three jars are tried.
async fn impling_jar_part(address: std::net::SocketAddr, players: &std::path::Path) {
    let mut hunter = hunter_login(
        address,
        players,
        "jarman",
        [3222, 3219, 0],
        &[(0, 11238, 1), (1, 11238, 1), (2, 11238, 1)],
    )
    .await;
    hunter.pump(Duration::from_secs(2)).await;
    let mut tries = 0;
    while hunter_amount(&hunter, 11260) == 0 {
        assert!(tries < 3, "three baby impling jars rolled nothing");
        tries += 1;
        let slot = hunter.slot_of(93, 11238).expect("a baby impling jar");
        // "Loot" is the jar's third inventory option.
        hunter.send(item_option3(11238, slot)).await;
        let mut ping = Instant::now();
        let until = Instant::now() + Duration::from_secs(4);
        while Instant::now() < until && hunter_amount(&hunter, 11260) == 0 {
            hunter
                .pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
        }
    }
    assert_eq!(hunter_amount(&hunter, 11238), 3 - 1, "one jar opened");
    let others: Vec<i32> = hunter
        .containers
        .get(&93)
        .map(|slots| {
            slots
                .values()
                .map(|(id, _)| *id)
                .filter(|id| *id != 11260 && *id != 11238)
                .collect()
        })
        .unwrap_or_default();
    eprintln!("jarman looted a baby impling jar ({tries} tries): {others:?} and the impling jar");
    hunter.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// A Hunter character at `tile` with Hunter 99 and the inventory given.
async fn hunter_login(
    address: std::net::SocketAddr,
    players: &std::path::Path,
    name: &str,
    tile: [i32; 3],
    inventory: &[(i32, i32, i32)],
) -> Client {
    write_save_with(players, "traceone", name, tile, inventory, |save| {
        // Hunter 99: the catch roll always succeeds (the experience stays
        // under the tutorial's cap of 175).
        save["skills"][21]["static"] = Value::String("99".into());
        save["skills"][21]["dynamic"] = Value::String("99".into());
    });
    let (code, hunter) = Client::login(address, name).await;
    assert_eq!(code, 2, "{name}'s login");
    let mut hunter = hunter.unwrap();
    hunter
        .until(Duration::from_secs(10), "the rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    hunter
}

/// Whether a chunk update (230) since `frame` carries a GraphicUpdateFlag
/// (17) of graphic `id`.
fn hunter_chunk_graphic(c: &Client, frame: usize, id: i32) -> bool {
    let [hi, lo] = [(id >> 8) as u8, id as u8];
    c.frames[frame..].iter().any(|f| {
        f.opcode == 230
            && f.payload
                .windows(4)
                .any(|w| w[0] == 17 && w[2] == hi && w[3] == lo)
    })
}

/// MagicBoxSetting: a magic box (10025) "activate"d among the Falador
/// imps (708) at 2934,3301 until an imp walks in. The catch's
/// PacketDispatch.sendPositionedGraphic (932, PositionedGraphic's 17) is
/// seen, the box is caught (19226) and "check" hands back an imp-in-a-box
/// (10027) in place of the magic box, with Hunter experience (the tutorial's cap holds it
/// under the 450 the imp gives). HunterNPC.tick's imp teleport (one in 1000
/// a tick for every imp) sends sendGraphics(1119, location) as a chunk
/// GraphicUpdateFlag: the part waits for one from the imps in view.
async fn magic_box_part(address: std::net::SocketAddr, players: &std::path::Path) {
    let mut hunter = hunter_login(
        address,
        players,
        "impman",
        [2936, 3303, 0],
        &[(0, 10025, 1)],
    )
    .await;
    let start = hunter.frames.len();
    let begun = Instant::now();
    let before = hunter.skills.get(&21).map(|s| s.1).unwrap_or(0);
    let deadline = Instant::now() + Duration::from_secs(300);
    let mut tries = 0;
    let caught = loop {
        assert!(
            Instant::now() < deadline,
            "no imp was caught in five minutes"
        );
        tries += 1;
        let at = hunter.position();
        let (frame, from) = (hunter.frames.len(), hunter.messages.len());
        let slot = hunter.slot_of(93, 10025).expect("a magic box to lay");
        hunter.send(item_option1(10025, slot)).await;
        hunter
            .until_pinging(Duration::from_secs(10), "the magic box laid", |c| {
                hunter_said(c, from, "You begin setting up the trap.")
                    && hunter_added(c, frame, at, 19223)
            })
            .await;
        let fell = "The magic box that you laid has fallen over.";
        let mut ping = Instant::now();
        while !hunter_added(&hunter, frame, at, 19226) && !hunter_said(&hunter, from, fell) {
            assert!(!hunter.closed, "impman was disconnected");
            hunter
                .pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
        }
        if hunter_added(&hunter, frame, at, 19226) {
            // MagicBoxSetting.handleCatch at counter 2 on a success.
            assert!(
                hunter.frames[frame..]
                    .iter()
                    .any(|f| f.opcode == 17 && f.payload.get(1..3) == Some(&[3, 164][..])),
                "the magic box's positioned graphic 932"
            );
            break at;
        }
        hunter
            .until_pinging(Duration::from_secs(5), "the fallen box", |c| {
                c.ground_ids(at).contains(&10025)
            })
            .await;
        hunter.send(take(10025, at[0], at[1])).await;
        hunter
            .until_pinging(Duration::from_secs(10), "the box picked up", |c| {
                c.slot_of(93, 10025).is_some()
            })
            .await;
        hunter.pump(Duration::from_secs(1)).await;
    };
    hunter
        .send(scenery_option1(19226, caught[0], caught[1]))
        .await;
    hunter
        .until_pinging(Duration::from_secs(15), "the box checked", |c| {
            hunter_amount(c, 10027) == 1 && hunter_amount(c, 10025) == 0
        })
        .await;
    hunter.pump(Duration::from_secs(1)).await;
    let after = hunter.skills.get(&21).map(|s| s.1).unwrap_or(0);
    assert!(
        after > before,
        "impman's hunter experience ({before} -> {after})"
    );
    // An imp's teleport graphic (1119) from the imps in view.
    let window = Duration::from_secs(360);
    let mut ping = Instant::now();
    while !hunter_chunk_graphic(&hunter, start, 1119) {
        assert!(
            begun.elapsed() < window,
            "no imp teleport graphic (1119) in six minutes"
        );
        assert!(!hunter.closed, "impman was disconnected");
        hunter
            .pump_pinging(&mut ping, Duration::from_millis(200))
            .await;
    }
    eprintln!(
        "impman caught an imp in a magic box at {caught:?} (laid {tries} time(s)), {} xp, and saw an imp teleport after {:?}",
        after - before,
        begun.elapsed()
    );
    hunter.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// HunterPlugin's "lay" on a ground item: a bird snare (10006) dropped in
/// Lumbridge is laid from the ground (GROUND_ITEM_ACTION 33, its fourth
/// option). Asked while standing on it, HunterPlugin.getDestination sends
/// the player one step off the snare's tile and TrapCreatePulse, which lays
/// at the player's tile, silently does nothing (the original's quirk);
/// asked again from there, the player walks onto the snare, the ground item
/// is taken and the snare set (19175), and "dismantle" hands it back.
async fn ground_lay_part(address: std::net::SocketAddr, players: &std::path::Path) {
    let mut hunter = hunter_login(
        address,
        players,
        "groundman",
        [3224, 3225, 0],
        &[(0, 10006, 1)],
    )
    .await;
    let at = hunter.position();
    hunter.send(item_option5(10006, 0)).await;
    hunter
        .until_pinging(Duration::from_secs(10), "the bird snare dropped", |c| {
            c.ground_ids(at).contains(&10006) && c.slot_of(93, 10006).is_none()
        })
        .await;
    hunter.pump(Duration::from_secs(1)).await;
    let from = hunter.messages.len();
    hunter.send(ground_option4(10006, at[0], at[1])).await;
    hunter
        .until_pinging(Duration::from_secs(10), "the step off the snare", |c| {
            c.position() != at
        })
        .await;
    hunter.pump(Duration::from_secs(3)).await;
    assert!(
        hunter.ground_ids(at).contains(&10006)
            && !hunter_said(&hunter, from, "You begin setting up the trap."),
        "nothing laid from the snare's own tile"
    );
    let (frame, from) = (hunter.frames.len(), hunter.messages.len());
    hunter.send(ground_option4(10006, at[0], at[1])).await;
    hunter
        .until_pinging(
            Duration::from_secs(15),
            "the bird snare laid from the ground",
            |c| {
                hunter_said(c, from, "You begin setting up the trap.")
                    && hunter_added(c, frame, at, 19175)
            },
        )
        .await;
    hunter.pump(Duration::from_secs(1)).await;
    assert!(
        !hunter.ground_ids(at).contains(&10006),
        "the ground snare taken"
    );
    assert_ne!(
        hunter.position(),
        at,
        "the player stepped off the snare's tile"
    );
    let from = hunter.messages.len();
    hunter.send(scenery_option1(19175, at[0], at[1])).await;
    hunter
        .until_pinging(Duration::from_secs(15), "the bird snare dismantled", |c| {
            hunter_amount(c, 10006) == 1 && hunter_said(c, from, "You dismantle the trap.")
        })
        .await;
    eprintln!("groundman laid a dropped bird snare at {at:?} from the ground");
    hunter.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// GROUND_ITEM_ACTION (33): a ground item's fourth option.
fn ground_option4(id: i32, x: i32, y: i32) -> Frame {
    frame(33, &[&be16(id), &be16(x), &le16(y)])
}

/// HunterPlugin's "lay" on a rabbit snare (10031) in Lumbridge: the snare
/// is set (19333) on the player's tile and the player steps off it;
/// RABBIT_SNARE lists no NPC, so nothing is ever caught, and "dismantle"
/// hands the snare back without experience.
async fn rabbit_snare_part(address: std::net::SocketAddr, players: &std::path::Path) {
    let mut hunter = hunter_login(
        address,
        players,
        "rabbitman",
        [3222, 3225, 0],
        &[(0, 10031, 1)],
    )
    .await;
    let before = hunter.skills.get(&21).map(|s| s.1);
    let at = hunter.position();
    let (frame, from) = (hunter.frames.len(), hunter.messages.len());
    hunter.send(item_option1(10031, 0)).await;
    hunter
        .until_pinging(Duration::from_secs(10), "the rabbit snare laid", |c| {
            hunter_said(c, from, "You begin setting up the trap.")
                && hunter_added(c, frame, at, 19333)
        })
        .await;
    assert_eq!(hunter_amount(&hunter, 10031), 0, "the snare laid");
    hunter.pump(Duration::from_secs(2)).await;
    let from = hunter.messages.len();
    hunter.send(scenery_option1(19333, at[0], at[1])).await;
    hunter
        .until_pinging(
            Duration::from_secs(15),
            "the rabbit snare dismantled",
            |c| hunter_amount(c, 10031) == 1 && hunter_said(c, from, "You dismantle the trap."),
        )
        .await;
    hunter.pump(Duration::from_secs(1)).await;
    assert_eq!(
        hunter.skills.get(&21).map(|s| s.1),
        before,
        "no experience for an empty snare"
    );
    eprintln!("rabbitman laid and dismantled a rabbit snare at {at:?}");
    hunter.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// HunterPlugin's "set-trap" on the Piscatoris young tree (19205) at
/// 2316,3523 (facing so that its hooks are the tiles west and east of it)
/// with a knife (946) and logs (1511): the deadfall is set (19206) and a log
/// used, a wild kebbit (5089, spawned on the west hook) walks in, faces the
/// trap (DeadfallSetting.canCatch's `faceLocation`, an NPC's face mask) and
/// is caught (19213 or 19214, then 19218), and "check" hands over kebbit fur
/// (10113), bones (526) and 128 Hunter experience with the young tree back.
/// A deadfall that collapses (100 ticks, the tree back) is set again.
async fn deadfall_part(address: std::net::SocketAddr, players: &std::path::Path) {
    let tree = [2316, 3523, 0];
    let mut hunter = hunter_login(
        address,
        players,
        "fallman",
        [2318, 3524, 0],
        &[
            (0, 946, 1),
            (1, 1511, 1),
            (2, 1511, 1),
            (3, 1511, 1),
            (4, 1511, 1),
        ],
    )
    .await;
    let before = hunter.skills.get(&21).map(|s| s.1);
    let deadline = Instant::now() + Duration::from_secs(300);
    let mut tries = 0;
    loop {
        assert!(
            Instant::now() < deadline,
            "no wild kebbit was caught in five minutes"
        );
        tries += 1;
        let logs = hunter_amount(&hunter, 1511);
        assert!(logs > 0, "a log to set the deadfall with");
        let (frame, from) = (hunter.frames.len(), hunter.messages.len());
        hunter.send(scenery_option1(19205, tree[0], tree[1])).await;
        hunter
            .until_pinging(Duration::from_secs(15), "the deadfall set", |c| {
                hunter_said(c, from, "You begin setting up the trap.")
                    && hunter_added(c, frame, tree, 19206)
            })
            .await;
        assert_eq!(hunter_amount(&hunter, 1511), logs - 1, "a log used");
        let set = hunter.frames.len();
        let mut ping = Instant::now();
        while !hunter_added(&hunter, set, tree, 19218) && !hunter_added(&hunter, set, tree, 19205) {
            assert!(!hunter.closed, "fallman was disconnected");
            hunter
                .pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
        }
        if hunter_added(&hunter, set, tree, 19218) {
            assert!(
                hunter_added(&hunter, set, tree, 19213) || hunter_added(&hunter, set, tree, 19214),
                "the deadfall fell on the kebbit's side first"
            );
            break;
        }
        hunter.pump(Duration::from_secs(1)).await;
    }
    let frame = hunter.frames.len();
    hunter.send(scenery_option1(19218, tree[0], tree[1])).await;
    hunter
        .until_pinging(Duration::from_secs(15), "the deadfall checked", |c| {
            hunter_amount(c, 10113) == 1
                && hunter_amount(c, 526) == 1
                && hunter_added(c, frame, tree, 19205)
        })
        .await;
    hunter.pump(Duration::from_secs(1)).await;
    let after = hunter.skills.get(&21).map(|s| s.1);
    assert_eq!(
        after.zip(before).map(|(a, b)| a - b),
        Some(128),
        "fallman's hunter experience"
    );
    assert_eq!(hunter_amount(&hunter, 946), 1, "the knife kept");
    eprintln!(
        "fallman caught a wild kebbit in a deadfall at {tree:?} (set {tries} time(s)) for 128 xp"
    );
    hunter.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// HunterPlugin's "lay" on a box trap among the Piscatoris ferrets (5081):
/// the ferret walks in, the box shakes (19189) and "check" hands over the
/// ferret (10092), the box and 100 Hunter experience. A box that collapses
/// is picked up and laid again.
async fn box_trap_part(address: std::net::SocketAddr, players: &std::path::Path) {
    let mut hunter = hunter_login(
        address,
        players,
        "boxman",
        [2314, 3506, 0],
        &[(0, 10008, 1)],
    )
    .await;
    let before = hunter.skills.get(&21).map(|s| s.1);
    let deadline = Instant::now() + Duration::from_secs(300);
    let mut tries = 0;
    let caught = loop {
        assert!(
            Instant::now() < deadline,
            "no ferret was caught in five minutes"
        );
        tries += 1;
        let at = hunter.position();
        let (frame, from) = (hunter.frames.len(), hunter.messages.len());
        let slot = hunter.slot_of(93, 10008).expect("a box trap to lay");
        hunter.send(item_option1(10008, slot)).await;
        hunter
            .until_pinging(Duration::from_secs(10), "the box trap laid", |c| {
                hunter_said(c, from, "You begin setting up the trap.")
                    && hunter_added(c, frame, at, 19187)
            })
            .await;
        let fell = "The box trap that you laid has fallen over.";
        let mut ping = Instant::now();
        while !hunter_added(&hunter, frame, at, 19189) && !hunter_said(&hunter, from, fell) {
            assert!(!hunter.closed, "boxman was disconnected");
            hunter
                .pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
        }
        if hunter_added(&hunter, frame, at, 19189) {
            break at;
        }
        hunter
            .until_pinging(Duration::from_secs(5), "the fallen box", |c| {
                c.ground_ids(at).contains(&10008)
            })
            .await;
        hunter.send(take(10008, at[0], at[1])).await;
        hunter
            .until_pinging(Duration::from_secs(10), "the box picked up", |c| {
                c.slot_of(93, 10008).is_some()
            })
            .await;
        hunter.pump(Duration::from_secs(1)).await;
    };
    hunter
        .send(scenery_option1(19189, caught[0], caught[1]))
        .await;
    hunter
        .until_pinging(Duration::from_secs(15), "the box checked", |c| {
            hunter_amount(c, 10092) == 1 && hunter_amount(c, 10008) == 1
        })
        .await;
    hunter.pump(Duration::from_secs(1)).await;
    let after = hunter.skills.get(&21).map(|s| s.1);
    assert_eq!(
        after.zip(before).map(|(a, b)| a - b),
        Some(100),
        "boxman's hunter experience"
    );
    eprintln!(
        "boxman caught a ferret in a box trap at {caught:?} (laid {tries} time(s)) for 100 xp"
    );
    hunter.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// HunterPlugin's "set-trap" on the young tree (19679) at 3538,3445 by the
/// Canifis swamp lizards (5117), with a small fishing net (303) and a rope
/// (954): the tree bends (19678), the net (19651) lies on the player's
/// side, a lizard walks into it, the tree is caught (19675) and "check"
/// hands back the net and rope with a swamp lizard (10149) and 152 Hunter
/// experience, and the young tree is back. A collapsed trap's net and rope
/// are picked up and the trap set again.
async fn net_trap_part(address: std::net::SocketAddr, players: &std::path::Path) {
    let tree = [3538, 3445, 0];
    let side = [3537, 3445, 0];
    let mut hunter = hunter_login(
        address,
        players,
        "netman",
        side,
        &[(0, 303, 1), (1, 954, 1)],
    )
    .await;
    let before = hunter.skills.get(&21).map(|s| s.1);
    let deadline = Instant::now() + Duration::from_secs(300);
    let mut tries = 0;
    loop {
        assert!(
            Instant::now() < deadline,
            "no swamp lizard was caught in five minutes"
        );
        tries += 1;
        let (frame, from) = (hunter.frames.len(), hunter.messages.len());
        hunter.send(scenery_option1(19679, tree[0], tree[1])).await;
        hunter
            .until_pinging(Duration::from_secs(15), "the net trap set", |c| {
                hunter_added(c, frame, tree, 19678) && hunter_added(c, frame, side, 19651)
            })
            .await;
        assert_eq!(
            hunter_amount(&hunter, 303) + hunter_amount(&hunter, 954),
            0,
            "the net and rope used"
        );
        let fell = "The net trap that you constructed has collapsed.";
        let mut ping = Instant::now();
        while !hunter_added(&hunter, frame, tree, 19675) && !hunter_said(&hunter, from, fell) {
            assert!(!hunter.closed, "netman was disconnected");
            hunter
                .pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
        }
        if hunter_added(&hunter, frame, tree, 19675) {
            break;
        }
        for id in [303, 954] {
            hunter
                .until_pinging(Duration::from_secs(5), "the collapsed trap's items", |c| {
                    c.ground_ids(tree).contains(&id)
                })
                .await;
            hunter.send(take(id, tree[0], tree[1])).await;
            hunter
                .until_pinging(Duration::from_secs(10), "an item picked up", |c| {
                    c.slot_of(93, id).is_some()
                })
                .await;
        }
        hunter.pump(Duration::from_secs(1)).await;
    }
    let frame = hunter.frames.len();
    hunter.send(scenery_option1(19675, tree[0], tree[1])).await;
    hunter
        .until_pinging(Duration::from_secs(15), "the net trap checked", |c| {
            hunter_amount(c, 10149) == 1
                && hunter_amount(c, 303) == 1
                && hunter_amount(c, 954) == 1
                && hunter_added(c, frame, tree, 19679)
        })
        .await;
    hunter.pump(Duration::from_secs(1)).await;
    let after = hunter.skills.get(&21).map(|s| s.1);
    assert_eq!(
        after.zip(before).map(|(a, b)| a - b),
        Some(152),
        "netman's hunter experience"
    );
    eprintln!(
        "netman caught a swamp lizard in a net trap at {tree:?} (set {tries} time(s)) for 152 xp"
    );
    hunter.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// HunterPlugin's "lay" on a bird snare in the Feldip crimson swift area,
/// TrapCreatePulse, HunterManager's tick hook, HunterNPC's movement
/// destination and `updateLocation` catching a crimson swift (5073), the
/// catch pulse and HunterPlugin's "check" with TrapDismantlePulse: 34
/// Hunter experience, 8 red feathers (10088), raw bird meat (9978), bones
/// (526) and the snare back. The world is in dev mode, so a hook's chance
/// location is always offered; a snare that falls over (100 ticks without
/// a catch) is picked up and laid again.
async fn bird_snare_part(address: std::net::SocketAddr, players: &std::path::Path) {
    let said =
        |c: &Client, from: usize, line: &str| c.messages[from..].iter().any(|(_, m)| m == line);
    let amount = |c: &Client, id: i32| -> i32 {
        c.containers
            .get(&93)
            .map(|slots| {
                slots
                    .values()
                    .filter(|(item, _)| *item == id)
                    .map(|(_, n)| *n)
                    .sum()
            })
            .unwrap_or(0)
    };
    let added = |c: &Client, from: usize, at: [i32; 3], id: i32| {
        c.locs
            .iter()
            .any(|(n, add, xy, _, i)| *n >= from && *add && *xy == [at[0], at[1]] && *i == id)
    };
    let tile = [2605, 2890, 0];
    write_save_with(
        players,
        "traceone",
        "snareman",
        tile,
        &[(0, 10006, 1)],
        |save| {
            // Hunter 99: the catch roll always succeeds (the experience stays
            // under the tutorial's cap of 175).
            save["skills"][21]["static"] = Value::String("99".into());
            save["skills"][21]["dynamic"] = Value::String("99".into());
        },
    );
    let (code, hunter) = Client::login(address, "snareman").await;
    assert_eq!(code, 2, "snareman's login");
    let mut hunter = hunter.unwrap();
    hunter
        .until(Duration::from_secs(10), "snareman's rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    let before = hunter.skills.get(&21).map(|s| s.1);
    let deadline = Instant::now() + Duration::from_secs(300);
    let mut tries = 0;
    let caught = loop {
        assert!(
            Instant::now() < deadline,
            "no crimson swift was caught in five minutes"
        );
        tries += 1;
        let at = hunter.position();
        let frame = hunter.frames.len();
        let from = hunter.messages.len();
        let slot = hunter.slot_of(93, 10006).expect("a bird snare to lay");
        hunter.send(item_option1(10006, slot)).await;
        hunter
            .until_pinging(Duration::from_secs(10), "the snare laid", |c| {
                said(c, from, "You begin setting up the trap.") && added(c, frame, at, 19175)
            })
            .await;
        assert_eq!(
            amount(&hunter, 10006),
            0,
            "the laid snare left the inventory"
        );
        // A crimson swift walks into it (19180), or it falls over.
        let mut ping = Instant::now();
        let fell = "The bird snare that you laid has fallen over.";
        while !added(&hunter, frame, at, 19180) && !said(&hunter, from, fell) {
            assert!(!hunter.closed, "snareman was disconnected");
            hunter
                .pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
        }
        if added(&hunter, frame, at, 19180) {
            break at;
        }
        hunter
            .until_pinging(Duration::from_secs(5), "the fallen snare", |c| {
                c.ground_ids(at).contains(&10006)
            })
            .await;
        hunter.send(take(10006, at[0], at[1])).await;
        hunter
            .until_pinging(Duration::from_secs(10), "the snare picked up", |c| {
                c.slot_of(93, 10006).is_some()
            })
            .await;
        // Lay it from its own tile again.
        hunter.pump(Duration::from_secs(1)).await;
    };
    hunter
        .send(scenery_option1(19180, caught[0], caught[1]))
        .await;
    hunter
        .until_pinging(Duration::from_secs(15), "the snare checked", |c| {
            amount(c, 10088) == 8
                && amount(c, 9978) == 1
                && amount(c, 526) == 1
                && amount(c, 10006) == 1
        })
        .await;
    hunter.pump(Duration::from_secs(1)).await;
    let after = hunter.skills.get(&21).map(|s| s.1);
    assert_eq!(
        after.zip(before).map(|(a, b)| a - b),
        Some(34),
        "snareman's hunter experience"
    );
    eprintln!(
        "snareman caught a crimson swift in a bird snare at {caught:?} (laid {tries} time(s)) and checked it for 34 xp, 8 red feathers, raw bird meat, bones and the snare"
    );
    hunter.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// CowMilkingPlugin: the dairy cow 8689's "Milk" option, then a bucket used
/// on it (BucketHandler through `UseWithHandler.HANDLERS`).
async fn use_milk_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let held = |c: &Client, id: i32| {
        c.containers
            .get(&93)
            .map(|slots| slots.values().filter(|(item, _)| *item == id).count())
            .unwrap_or(0)
    };
    let start = [3251, 3273, 0];
    write_save(
        &players,
        "traceone",
        "usemilk",
        start,
        &[(0, 1925, 1), (1, 1925, 1)],
    );
    let (code, milk) = Client::login(address, "usemilk").await;
    assert_eq!(code, 2, "usemilk's login");
    let mut milk = milk.unwrap();
    milk.until(Duration::from_secs(10), "usemilk's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let from = milk.messages.len();
    // The option: eight ticks later the first bucket is milk.
    milk.send(scenery_option1(8689, 3252, 3275)).await;
    milk.until_pinging(Duration::from_secs(30), "the first bucket of milk", |c| {
        held(c, 1927) == 1
    })
    .await;
    // A bucket on the cow: a new milking pulse takes the old one's place.
    let slot = milk.containers[&93]
        .iter()
        .find(|(_, (item, _))| *item == 1925)
        .map(|(slot, _)| *slot)
        .expect("a bucket is left");
    milk.send(use_with_scenery(1925, slot, 8689, 3252, 3275))
        .await;
    milk.until_pinging(Duration::from_secs(30), "the second bucket of milk", |c| {
        held(c, 1927) == 2 && held(c, 1925) == 0
    })
    .await;
    let lines: Vec<&str> = milk.messages[from..]
        .iter()
        .map(|(_, m)| m.as_str())
        .collect();
    // The save has debug on: UseWithHandler$3 names the handler it ran.
    assert_eq!(
        lines.iter().filter(|m| **m == "You milk the cow.").count(),
        2,
        "usemilk's messages: {lines:?}"
    );
    assert!(
        lines
            .iter()
            .any(|m| m.starts_with("Handler=BucketHandler, used item=")),
        "the bucket handler's debug line: {lines:?}"
    );
    eprintln!(
        "usemilk milked the dairy cow 8689 twice from {:?}",
        milk.position()
    );
    milk.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
    milk_without_bucket_scenario(address, saves).await;
}

/// CowMilkingPlugin without a bucket or a pail: `open(3807, true, true)`
/// opens the ported GillieGroatsDialogue (world/content/lumbridge,
/// docs/gillie-groats-dialogue.md), whose two arguments take her laughing
/// lesson. Gillie (3807) stands by the cow; the lesson is walked to the
/// Continue that closes it, and nothing is milked.
async fn milk_without_bucket_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let (mut one, gillie) =
        near_npc(address, saves, "nomilk", [3251, 3273, 0], &[], |_| {}, 3807).await;
    let from = one.texts.len();
    one.send(scenery_option1(8689, 3252, 3275)).await;
    let first = "Tee hee! You've never milked a cow before, have you?";
    one.until_pinging(Duration::from_secs(30), "Gillie's laugh", |c| {
        c.texts[from..].iter().any(|(_, _, t)| t == first)
    })
    .await;
    let at = one.texts[from..]
        .iter()
        .find(|(_, _, t)| t == first)
        .map(|(_, p, _)| *p)
        .unwrap();
    assert_eq!(at >> 16, 241, "nomilk: Gillie's first line's chatbox");
    let steps = [
        ("Erm... No. How could you tell?", 64),
        ("spilling milk all over the floor", 242),
        ("I really should have guessed that one", 65),
        ("Try it again with", 242),
        ("Right, I'll do that.", 64),
    ];
    for (expect, chatbox) in steps {
        converse(&mut one, gillie, Press::Next, expect, chatbox).await;
    }
    assert_eq!(
        one.containers.get(&93).map_or(0, |c| c.len()),
        0,
        "nomilk: nothing is milked"
    );
    conversation_ends(one).await;
    eprintln!("nomilk: the cow without a bucket opened Gillie's lesson");
}

async fn use_cook_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let held = |c: &Client, id: i32| {
        c.containers
            .get(&93)
            .map(|slots| slots.values().filter(|(item, _)| *item == id).count())
            .unwrap_or(0)
    };
    let start = [3152, 3207, 0];
    write_save_with(
        &players,
        "traceone",
        "usecook",
        start,
        &[
            (0, 1921, 1),
            (1, 2142, 1),
            (2, 317, 1),
            (3, 317, 1),
            (4, 317, 1),
        ],
        |save| {
            // Three experience short of cooking level 2: the first cooked
            // shrimp (30) gains the level.
            save["skills"][7]["experience"] = Value::String("80.0".into());
            save.as_object_mut()
                .unwrap()
                .entry("attributes")
                .or_insert_with(|| Value::Array(vec![]))
                .as_array_mut()
                .unwrap()
                .push(
                    serde_json::json!({"key": "tutorial:complete", "type": "bool", "value": true}),
                );
        },
    );
    let (code, cook) = Client::login(address, "usecook").await;
    assert_eq!(code, 2, "usecook's login");
    let mut cook = cook.unwrap();
    // tutorial:complete: the welcome screen (378) and its play button.
    cook.until(Duration::from_secs(10), "usecook's lobby", |c| {
        c.base.is_some() && c.frames.iter().any(|f| f.opcode == 164)
    })
    .await;
    cook.send(button(378, 140)).await;
    cook.until(Duration::from_secs(10), "usecook in the game world", |c| {
        !c.updates.is_empty()
    })
    .await;
    // A bowl of water: no cooking row, no roll.
    cook.send(use_with_scenery(1921, 0, 5631, 3150, 3205)).await;
    cook.until(Duration::from_secs(20), "a bowl of hot water", |c| {
        held(c, 4456) == 1 && held(c, 1921) == 0
    })
    .await;
    let at = cook.position();
    eprintln!(
        "usecook heated a bowl of water at the fire 5631 at [3150, 3205, 0]: walked {start:?} -> {at:?}"
    );
    assert_ne!(at, start, "usecook walked to the fire");
    // Cooked meat: burnt on purpose.
    let from = cook.messages.len();
    cook.send(use_with_scenery(2142, 1, 5631, 3150, 3205)).await;
    cook.until(Duration::from_secs(20), "burnt meat", |c| {
        held(c, 2146) == 1 && held(c, 2142) == 0
    })
    .await;
    assert!(
        cook.messages[from..]
            .iter()
            .any(|(_, m)| m == "You deliberately burn the perfectly good piece of meat."),
        "usecook's burnt meat message: {:?}",
        &cook.messages[from..]
    );
    // Three raw shrimps: the amount chatbox, then "All" (child 3, the file's button 2).
    let from = cook.messages.len();
    let opened = cook.opened.len();
    cook.send(use_with_scenery(317, 2, 5631, 3150, 3205)).await;
    cook.until(Duration::from_secs(20), "the cooking chatbox", |c| {
        c.opened[opened..].iter().any(|(_, id)| *id == 307)
    })
    .await;
    assert!(
        cook.texts
            .iter()
            .any(|(_, _, text)| text == "<br><br><br><br>Raw shrimps"),
        "the chatbox names the food"
    );
    // The interpreter hands the file `child - 1`: "All" is button 2.
    cook.send(continue_option(307, 3)).await;
    cook.until_pinging(Duration::from_secs(40), "three shrimps cooked", |c| {
        held(c, 317) == 0 && held(c, 315) + held(c, 7954) == 3
    })
    .await;
    let lines: Vec<&str> = cook.messages[from..]
        .iter()
        .map(|(_, m)| m.as_str())
        .filter(|m| m.contains("shrimps"))
        .collect();
    assert_eq!(lines.len(), 3, "a message per shrimp: {lines:?}");
    for line in &lines {
        assert!(
            [
                "You manage to cook some shrimps.",
                "You accidentally burn some shrimps."
            ]
            .contains(line),
            "{line}"
        );
    }
    let cooked = held(&cook, 315);
    eprintln!(
        "usecook cooked {cooked} and burnt {} of three shrimps; cooking {:?}",
        held(&cook, 7954),
        cook.skills.get(&7)
    );
    if cooked > 0 {
        // 30 experience a shrimp (the client's skill packet for cooking).
        let experience = cook.skills.get(&7).map(|s| s.1).unwrap_or(0);
        assert!(experience > 80, "cooking experience after {cooked} shrimps");
        // LevelUp.levelup for a tutorial-complete player.
        assert!(
            cook.messages[from..].iter().any(
                |(_, m)| m == "You've just advanced a Cooking level! You have reached level 2."
            ),
            "the level-up message: {:?}",
            &cook.messages[from..]
        );
    }
    cook.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The content use-with listeners installed from `world::global_items2` and
/// `world::item_on_npc` (docs/live-world.md): two buckets and a jug at the
/// Lumbridge castle fountain (WaterSourceListener's fill pulse, one vessel a
/// tick), a jug at the well west of the castle (only a bucket goes down a
/// well) and bones fed to a Varrock stray dog (FeedOnStrayDog).
/// A character that has completed the tutorial (no experience cap), at
/// Cooking 99: the welcome screen (378) and its play button.
async fn cook_recipes_login(
    address: std::net::SocketAddr,
    players: &std::path::Path,
    name: &str,
    start: [i32; 3],
    inventory: &[(i32, i32, i32)],
) -> Client {
    write_save_with(players, "traceone", name, start, inventory, |save| {
        save["skills"][7]["static"] = Value::String("99".into());
        save["skills"][7]["dynamic"] = Value::String("99".into());
        save["skills"][7]["experience"] = Value::String("13034431.0".into());
        save.as_object_mut()
            .unwrap()
            .entry("attributes")
            .or_insert_with(|| Value::Array(vec![]))
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({"key": "tutorial:complete", "type": "bool", "value": true}));
    });
    let (code, client) = Client::login(address, name).await;
    assert_eq!(code, 2, "{name}'s login");
    let mut client = client.unwrap();
    client
        .until(Duration::from_secs(10), "the lobby", |c| {
            c.base.is_some() && c.frames.iter().any(|f| f.opcode == 164)
        })
        .await;
    client.send(button(378, 140)).await;
    client
        .until(Duration::from_secs(10), "the game world", |c| {
            !c.updates.is_empty()
        })
        .await;
    client
}

/// The cooking recipes beside CookingRewrite (docs/cooking-recipes.md):
/// DoughMakingListener's dialogue and runTask, PieShellListener, PieListener
/// with its skill dialogue and MixScript, PizzaListener, SkeweredFoodListener,
/// WatermelonSliceListener, ChocolateBarCutter's pulse, WineFermentListener
/// with WineFermentingPulse, a fire lit with a tinderbox cooking a shrimp
/// (CookingRewrite on a player-lit fire, which refuses a pie), and
/// DairyChurnOptionPlugin, DairyChurnDialogue and DairyChurnPulse at the
/// churn north of Lumbridge, and a berry pie baked on the Range 36973 east of Lumbridge.
async fn cook_recipes_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let held = |c: &Client, id: i32| {
        c.containers
            .get(&93)
            .map(|slots| slots.values().filter(|(item, _)| *item == id).count())
            .unwrap_or(0)
    };
    let said =
        |c: &Client, from: usize, line: &str| c.messages[from..].iter().any(|(_, m)| m == line);
    let count = |c: &Client, from: usize, line: &str| {
        c.messages[from..].iter().filter(|(_, m)| m == line).count()
    };
    let start = [3226, 3146, 0];
    let inventory = [
        (0, 1929, 1),
        (1, 1933, 1),
        (2, 2313, 1),
        (3, 2315, 1),
        (4, 1951, 1),
        (5, 1951, 1),
        (6, 1982, 1),
        (7, 2283, 1),
        (8, 1985, 1),
        (9, 1987, 1),
        (10, 1937, 1),
        (11, 946, 1),
        (12, 1973, 1),
        (13, 1973, 1),
        (14, 5982, 1),
        (15, 7225, 1),
        (16, 3226, 1),
        (17, 590, 1),
        (18, 1511, 1),
        (19, 317, 1),
    ];
    let mut cook = cook_recipes_login(address, &players, "cookmix", start, &inventory).await;
    let from = cook.messages.len();

    // DoughMakingListener: a bucket of water on the flour opens the four
    // options (232); option 2 (child 3, the file's button 2) is pastry dough,
    // made by runTask's pulse a tick later.
    let opened = cook.opened.len();
    cook.send(use_item_on_item(1929, 0, 1933, 1)).await;
    cook.until_pinging(Duration::from_secs(20), "the dough options", |c| {
        c.opened[opened..].iter().any(|(_, id)| *id == 232)
    })
    .await;
    cook.send(continue_option(232, 3)).await;
    cook.until_pinging(Duration::from_secs(20), "pastry dough", |c| {
        held(c, 1953) == 1
            && held(c, 1925) == 1
            && held(c, 1931) == 1
            && said(
                c,
                from,
                "You mix the flour and the water to make some pastry dough.",
            )
    })
    .await;

    // PieShellListener: one of each, at once.
    let (dish, dough) = (
        cook.slot_of(93, 2313).unwrap(),
        cook.slot_of(93, 1953).unwrap(),
    );
    cook.send(use_item_on_item(2313, dish, 1953, dough)).await;
    cook.until_pinging(Duration::from_secs(20), "the second pie shell", |c| {
        held(c, 2315) == 2
            && said(
                c,
                from,
                "You put the pastry dough into the pie dish to make a pie shell.",
            )
    })
    .await;

    // PieListener: two of each, the ONE_OPTION dialogue (309) and "All"
    // (child 3): MixScript fills both shells, two ticks apart.
    let opened = cook.opened.len();
    let (berries, shell) = (
        cook.slot_of(93, 1951).unwrap(),
        cook.slot_of(93, 2315).unwrap(),
    );
    cook.send(use_item_on_item(1951, berries, 2315, shell))
        .await;
    cook.until_pinging(Duration::from_secs(20), "the pie dialogue", |c| {
        c.opened[opened..].iter().any(|(_, id)| *id == 309)
    })
    .await;
    cook.send(continue_option(309, 3)).await;
    cook.until_pinging(Duration::from_secs(30), "two uncooked berry pies", |c| {
        held(c, 2321) == 2 && count(c, from, "You fill the pie with redberries.") == 2
    })
    .await;
    assert_eq!(
        (held(&cook, 1951), held(&cook, 2315)),
        (0, 0),
        "both pies are filled"
    );

    // PizzaListener: tomato on the base, cheese on the incomplete pizza.
    let (tomato, base) = (
        cook.slot_of(93, 1982).unwrap(),
        cook.slot_of(93, 2283).unwrap(),
    );
    cook.send(use_item_on_item(1982, tomato, 2283, base)).await;
    cook.until_pinging(Duration::from_secs(20), "an incomplete pizza", |c| {
        held(c, 2285) == 1 && said(c, from, "You add the tomato to the pizza.")
    })
    .await;
    let (cheese, pizza) = (
        cook.slot_of(93, 1985).unwrap(),
        cook.slot_of(93, 2285).unwrap(),
    );
    cook.send(use_item_on_item(1985, cheese, 2285, pizza)).await;
    cook.until_pinging(Duration::from_secs(20), "an uncooked pizza", |c| {
        held(c, 2287) == 1 && said(c, from, "You add the cheese to the pizza.")
    })
    .await;

    // SkeweredFoodListener and WatermelonSliceListener.
    let (rabbit, spit) = (
        cook.slot_of(93, 3226).unwrap(),
        cook.slot_of(93, 7225).unwrap(),
    );
    cook.send(use_item_on_item(3226, rabbit, 7225, spit)).await;
    cook.until_pinging(Duration::from_secs(20), "a skewered rabbit", |c| {
        held(c, 7224) == 1 && held(c, 7225) == 0
    })
    .await;
    let (melon, knife) = (
        cook.slot_of(93, 5982).unwrap(),
        cook.slot_of(93, 946).unwrap(),
    );
    cook.send(use_item_on_item(5982, melon, 946, knife)).await;
    cook.until_pinging(Duration::from_secs(20), "three watermelon slices", |c| {
        held(c, 5984) == 3 && said(c, from, "You slice the watermelon into three slices.")
    })
    .await;

    // ChocolateBarCutter: the knife on a bar cuts both bars, one a pulse.
    let (knife, bar) = (
        cook.slot_of(93, 946).unwrap(),
        cook.slot_of(93, 1973).unwrap(),
    );
    cook.send(use_item_on_item(946, knife, 1973, bar)).await;
    cook.until_pinging(Duration::from_secs(20), "two chocolate dusts", |c| {
        held(c, 1975) == 2 && held(c, 1973) == 0
    })
    .await;

    // WineFermentListener: unfermented wine, then WineFermentingPulse's
    // ninth run makes it a jug of wine or a jug of bad wine.
    let (grapes, jug) = (
        cook.slot_of(93, 1987).unwrap(),
        cook.slot_of(93, 1937).unwrap(),
    );
    let cooking = cook.skills.get(&7).map(|s| s.1);
    cook.send(use_item_on_item(1987, grapes, 1937, jug)).await;
    cook.until_pinging(Duration::from_secs(20), "unfermented wine", |c| {
        held(c, 1995) == 1 && held(c, 1987) == 0
    })
    .await;
    cook.until_pinging(Duration::from_secs(30), "the fermented wine", |c| {
        held(c, 1995) == 0 && held(c, 1993) + held(c, 1991) == 1
    })
    .await;
    let wine = held(&cook, 1993) == 1;
    let gained = cook.skills.get(&7).map(|s| s.1);
    assert_eq!(
        gained.zip(cooking).map(|(a, b)| a - b),
        Some(if wine { 200 } else { 0 }),
        "a jug of wine is 200 experience, bad wine none"
    );

    // A fire lit with a tinderbox (FireMakingPulse) is a cooking fire 2732:
    // a raw shrimp is cooked on it, then the two pies are baked there.
    let fire_from = cook.messages.len();
    let (tinderbox, logs) = (
        cook.slot_of(93, 590).unwrap(),
        cook.slot_of(93, 1511).unwrap(),
    );
    cook.send(use_item_on_item(590, tinderbox, 1511, logs))
        .await;
    cook.until_pinging(Duration::from_secs(40), "the fire", |c| {
        said(c, fire_from, "The fire catches and the logs begin to burn.") && c.position() != start
    })
    .await;
    let shrimp = cook.slot_of(93, 317).unwrap();
    cook.send(use_with_scenery(317, shrimp, 2732, start[0], start[1]))
        .await;
    cook.until_pinging(
        Duration::from_secs(20),
        "a shrimp cooked on the fire",
        |c| held(c, 317) == 0 && held(c, 315) + held(c, 323) == 1,
    )
    .await;
    // A pie on the fire: PieCookingPulse wants a range.
    let from = cook.messages.len();
    let pie = cook.slot_of(93, 2321).unwrap();
    let opened = cook.opened.len();
    cook.send(use_with_scenery(2321, pie, 2732, start[0], start[1]))
        .await;
    cook.until(Duration::from_secs(20), "the pie chatbox", |c| {
        c.opened[opened..].iter().any(|(_, id)| *id == 307)
    })
    .await;
    cook.send(continue_option(307, 3)).await;
    cook.until_pinging(Duration::from_secs(20), "the range-only refusal", |c| {
        said(c, from, "This can only be cooked on a range.")
    })
    .await;
    assert_eq!(held(&cook, 2321), 2, "no pie is baked on a fire");
    eprintln!(
        "cookmix made pastry dough, a pie shell, two uncooked berry pies, an uncooked pizza, a skewered rabbit, watermelon slices, chocolate dust and {}, and cooked a shrimp on a fire lit with a tinderbox",
        if wine {
            "a jug of wine"
        } else {
            "a jug of bad wine"
        }
    );
    cook.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // DairyChurnOptionPlugin: the churn 35931 north of Lumbridge opens the
    // churn chatbox (74); its butter button (child 10, the dialogue's 9)
    // runs DairyChurnPulse: a pat of butter, the bucket, 40.5 experience.
    let start = [3191, 3273, 0];
    let mut churn = cook_recipes_login(
        address,
        &players,
        "cookchurn",
        start,
        &[(0, 1927, 1), (1, 1927, 1)],
    )
    .await;
    let from = churn.messages.len();
    let opened = churn.opened.len();
    churn.send(scenery_option1(35931, 3190, 3275)).await;
    churn
        .until_pinging(Duration::from_secs(20), "the churn chatbox", |c| {
            c.opened[opened..].iter().any(|(_, id)| *id == 74)
        })
        .await;
    churn.send(continue_option(74, 10)).await;
    churn
        .until_pinging(Duration::from_secs(30), "a pat of butter", |c| {
            held(c, 6697) == 1 && held(c, 1925) == 1 && said(c, from, "You make a pat of butter.")
        })
        .await;
    churn.pump(Duration::from_secs(6)).await;
    assert_eq!(held(&churn, 1927), 1, "one pat of butter was asked for");
    eprintln!("cookchurn churned a pat of butter at the churn 35931");
    churn.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // CookingRewrite's range path: the Range 36973 in the house east of
    // Lumbridge's church (36816 by the churn is a "Fireplace", which
    // PieCookingPulse refuses), so the player starts inside beside it.
    let start = [3231, 3197, 0];
    let mut range =
        cook_recipes_login(address, &players, "cookrange", start, &[(0, 2321, 1)]).await;
    range
        .send(use_with_scenery(2321, 0, 36973, 3230, 3196))
        .await;
    range
        .until_pinging(Duration::from_secs(30), "a baked pie", |c| {
            held(c, 2321) == 0 && held(c, 2325) + held(c, 2329) == 1
        })
        .await;
    eprintln!(
        "cookrange baked a berry pie on the range 36973 ({})",
        if held(&range, 2325) == 1 {
            "baked"
        } else {
            "burnt"
        }
    );
    range.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

async fn use_content_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let held = |c: &Client, id: i32| {
        c.containers
            .get(&93)
            .map(|slots| slots.values().filter(|(item, _)| *item == id).count())
            .unwrap_or(0)
    };
    // The fountain 36781 in the castle courtyard.
    let start = [3222, 3214, 0];
    write_save(
        &players,
        "traceone",
        "usefill",
        start,
        &[(0, 1925, 1), (1, 1925, 1), (2, 1935, 1)],
    );
    let (code, fill) = Client::login(address, "usefill").await;
    assert_eq!(code, 2, "usefill's login");
    let mut fill = fill.unwrap();
    fill.until(Duration::from_secs(10), "usefill's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let from = fill.messages.len();
    fill.send(use_with_scenery(1925, 0, 36781, 3221, 3210))
        .await;
    fill.until(Duration::from_secs(20), "two buckets of water", |c| {
        held(c, 1929) == 2 && held(c, 1925) == 0
    })
    .await;
    let lines: Vec<&str> = fill.messages[from..]
        .iter()
        .map(|(_, m)| m.as_str())
        .collect();
    assert_eq!(
        lines,
        ["You fill the bucket.", "You fill the bucket."],
        "usefill's bucket messages"
    );
    let at = fill.position();
    eprintln!(
        "usefill filled two buckets at the fountain 36781 at [3221, 3210, 0]: walked {start:?} -> {at:?}"
    );
    assert_ne!(at, start, "usefill walked to the fountain");
    assert_eq!(held(&fill, 1935), 1, "the jug is not the bucket's vessel");
    let from = fill.messages.len();
    fill.send(use_with_scenery(1935, 2, 36781, 3221, 3210))
        .await;
    fill.until(Duration::from_secs(20), "a jug of water", |c| {
        held(c, 1937) == 1 && held(c, 1935) == 0
    })
    .await;
    assert!(
        fill.messages[from..]
            .iter()
            .any(|(_, m)| m == "You fill the jug."),
        "usefill's jug message: {:?}",
        &fill.messages[from..]
    );
    fill.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // The well 884 west of the castle: a jug does not go down a well.
    let start = [3164, 3222, 0];
    write_save(&players, "traceone", "usewell", start, &[(0, 1935, 1)]);
    let (code, well) = Client::login(address, "usewell").await;
    assert_eq!(code, 2, "usewell's login");
    let mut well = well.unwrap();
    well.until(Duration::from_secs(10), "usewell's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let from = well.messages.len();
    well.send(use_with_scenery(1935, 0, 884, 3161, 3220)).await;
    let refusal = "If I drop my jug down there, I don't think I'm likely to get it back.";
    well.until(Duration::from_secs(20), "the well's refusal", |c| {
        c.messages[from..].iter().any(|(_, m)| m == refusal)
    })
    .await;
    assert_eq!(held(&well, 1935), 1, "usewell keeps the jug");
    eprintln!(
        "usewell used a jug on the well 884 at [3161, 3220, 0]: walked {start:?} -> {:?}",
        well.position()
    );
    well.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // A stray dog (5917) in Varrock: bones.
    let start = [3200, 3402, 0];
    write_save(&players, "traceone", "usedog", start, &[(0, 526, 1)]);
    let (code, dog) = Client::login(address, "usedog").await;
    assert_eq!(code, 2, "usedog's login");
    let mut dog = dog.unwrap();
    dog.until(Duration::from_secs(10), "usedog's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let stray = |c: &Client| {
        c.npcs
            .actors
            .iter()
            .find(|(_, n)| n.type_id == 5917)
            .map(|(i, _)| *i as i32)
    };
    dog.until(Duration::from_secs(15), "the stray dog", |c| {
        stray(c).is_some()
    })
    .await;
    // The stray dog wanders: a walk that ends without reaching it uses the
    // bones on it again (npc_action_until).
    let from = dog.messages.len();
    let index = npc_action_until(
        &mut dog,
        "the dog fed",
        stray,
        |index| use_with_npc(526, 0, index),
        |c| {
            c.messages[from..]
                .iter()
                .any(|(_, m)| m == "You feed the stray dog your bones.")
        },
    )
    .await;
    dog.until(Duration::from_secs(5), "the bones gone", |c| {
        held(c, 526) == 0
    })
    .await;
    eprintln!(
        "usedog fed bones to the stray dog (index {index}): walked {start:?} -> {:?}",
        dog.position()
    );
    dog.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // CiderOnForester: five ciders for the people (ids 1 to 5) of the
    // Seers' Village pub, each a two-line dialogue; the fifth finishes the
    // Seers' Village diary's task.
    let start = [2694, 3494, 0];
    write_save(
        &players,
        "traceone",
        "usecider",
        start,
        &[
            (0, 5763, 1),
            (1, 5763, 1),
            (2, 5763, 1),
            (3, 5763, 1),
            (4, 5763, 1),
        ],
    );
    let (code, cider) = Client::login(address, "usecider").await;
    assert_eq!(code, 2, "usecider's login");
    let mut cider = cider.unwrap();
    cider
        .until(Duration::from_secs(10), "usecider's rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    // The patron nearest the middle of the pub: the lambda asks that the
    // player stands inside the pub (2689,3488 to 2700,3498), and the same
    // NPC types walk the village outside it, so the first one in view can
    // lead the player out of the door.
    let patron = |c: &Client| {
        let base = c.base?;
        c.npcs
            .actors
            .iter()
            .filter(|(_, n)| (1..=5).contains(&n.type_id))
            .min_by_key(|(_, n)| {
                let (dx, dy) = (base[0] + n.tile[0] - 2694, base[1] + n.tile[1] - 3493);
                dx.abs().max(dy.abs())
            })
            .map(|(i, _)| *i as i32)
    };
    cider
        .until(Duration::from_secs(15), "a patron of the pub", |c| {
            patron(c).is_some()
        })
        .await;
    let read = |c: &Client, from: usize, what: &str| {
        c.texts[from..].iter().any(|(_, _, t)| t.contains(what))
    };
    let messages = cider.messages.len();
    for slot in 0..5 {
        // The patron can still wander out of the door while the player
        // walks to it; the lambda then answers nothing outside the pub, so
        // a stalled walk picks the patron nearest the middle again.
        let from = cider.texts.len();
        npc_action_until(
            &mut cider,
            "the patron's first line",
            patron,
            |index| use_with_npc(5763, slot, index),
            |c| read(c, from, "Ah, a glass of cider, Don't mind if I do!"),
        )
        .await;
        assert_eq!(
            held(&cider, 5763),
            5 - slot as usize,
            "the cider is still held"
        );
        let from = cider.texts.len();
        cider.send(continue_option(241, 5)).await;
        cider
            .until_pinging(Duration::from_secs(10), "the patron's thanks", |c| {
                read(c, from, "Thanks!") && held(c, 5763) == 4 - slot as usize
            })
            .await;
        cider.send(continue_option(241, 5)).await;
        tokio::time::sleep(Duration::from_millis(1300)).await;
    }
    cider
        .until_pinging(Duration::from_secs(10), "the diary's task", |c| {
            c.messages[messages..]
                .iter()
                .any(|(_, m)| m == "Achievement Diary has been updated.")
        })
        .await;
    eprintln!(
        "usecider gave five ciders to the pub's patrons: walked {start:?} -> {:?}",
        cider.position()
    );
    cider.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The engine timers: a saved character with 5 of its 10 hitpoints logs in;
/// `TimerRegistry.addAutoTimers` installs SkillRestore, which heals one
/// hitpoint once its counter passes 100 ticks (the client's skill packet for
/// hitpoints goes from 5 to 6, about a minute after login).
async fn heal_scenario(address: std::net::SocketAddr, saves: PathBuf) {
    let players = saves.join("players");
    let at = [3221, 3219, 0];
    write_save_with(&players, "traceone", "healone", at, &[], |save| {
        save["skills"][3]["lifepoints"] = Value::String("5".into());
    });
    let (code, one) = Client::login(address, "healone").await;
    assert_eq!(code, 2, "healone's login");
    let mut one = one.unwrap();
    let logged_in = Instant::now();
    one.until(Duration::from_secs(10), "healone's hitpoints", |c| {
        c.skills.get(&3).map(|s| s.0) == Some(5)
    })
    .await;
    one.until_pinging(Duration::from_secs(120), "a hitpoint restored", |c| {
        c.skills.get(&3).map(|s| s.0) == Some(6)
    })
    .await;
    let after = logged_in.elapsed();
    eprintln!(
        "healone's hitpoints 5 -> 6 after {:.1} s (SkillRestore: 100 ticks)",
        after.as_secs_f64()
    );
    assert!(
        after > Duration::from_secs(50) && after < Duration::from_secs(90),
        "one hitpoint about 100 ticks after login, not {after:?}"
    );
    one.writer.close(1000, "logout").await.unwrap();
}

/// Entity event dispatch (world/live/events.rs) reaching a hook the engine
/// registered: SkillRestore hooks PrayerActivatedEvent on every entity it
/// is registered for (`onRegister`), and its hook sets the hitpoints'
/// restore interval to 50 ticks with the counter at 0 when Rapid Heal is
/// switched on. A saved character with 4 of its 10 hitpoints and prayer 99
/// switches on Rapid Heal (prayer tab 271, button 23: varp 90 = 1) right
/// after login; the Prayer's dispatch reaches the hook, so the next
/// hitpoint comes about 50 ticks later. Without the dispatch it comes 100
/// ticks after login (SkillRestore's own counter).
async fn prayer_hook_scenario(address: std::net::SocketAddr, saves: PathBuf) {
    let players = saves.join("players");
    let at = [3223, 3219, 0];
    write_save_with(&players, "traceone", "hookone", at, &[], |save| {
        save["skills"][3]["lifepoints"] = Value::String("4".into());
        save["skills"][5]["static"] = Value::String("99".into());
        save["skills"][5]["dynamic"] = Value::String("99".into());
        save["skills"][5]["experience"] = Value::String("13034431.0".into());
    });
    let logged = Instant::now();
    let (code, one) = Client::login(address, "hookone").await;
    assert_eq!(code, 2, "hookone's login");
    let mut one = one.unwrap();
    one.until(Duration::from_secs(10), "hookone's hitpoints", |c| {
        c.skills.get(&3).map(|s| s.0) == Some(4)
    })
    .await;
    let mut payload = ((271i32 << 16) | 23).to_be_bytes().to_vec();
    payload.extend((-1i16).to_be_bytes());
    let rapid_heal = {
        let mut wire = vec![];
        updates::varp(90, 1)
            .write(Direction::ServerToClient, None, &mut wire)
            .unwrap();
        wire
    };
    let from = one.frames.len();
    one.send(Frame {
        opcode: 155,
        payload,
    })
    .await;
    one.until(Duration::from_secs(10), "Rapid Heal's varp", |c| {
        c.frames[from..].iter().any(|f| {
            let mut wire = vec![];
            f.write(Direction::ServerToClient, None, &mut wire).unwrap();
            wire == rapid_heal
        })
    })
    .await;
    let switched = Instant::now();
    let after_login = logged.elapsed();
    assert!(
        after_login < Duration::from_secs(15),
        "Rapid Heal switched on soon after login, not after {after_login:?}"
    );
    one.until_pinging(
        Duration::from_secs(45),
        "a hitpoint 50 ticks after Rapid Heal",
        |c| c.skills.get(&3).map(|s| s.0) == Some(5),
    )
    .await;
    let took = switched.elapsed();
    eprintln!(
        "hookone: Rapid Heal on {:.1} s after login; hitpoints 4 -> 5 after {:.1} s          (SkillRestore's PrayerActivatedEvent hook: 50 ticks, not 100 after login)",
        after_login.as_secs_f64(),
        took.as_secs_f64()
    );
    assert!(
        took > Duration::from_secs(25) && took < Duration::from_secs(40),
        "the hitpoint about 50 ticks after Rapid Heal, not {took:?}"
    );
    one.writer.close(1000, "logout").await.unwrap();
}

/// Where each entity event dispatch site runs (world/live/events.rs), seen
/// through the test probe (`boot::Options::event_probe`): the probed
/// players get a hook on every class but Tick that tells them each event as
/// a game message at the dispatch, so its frame index orders it against the
/// handler's own frames.
///
/// - ButtonClickEvent: PacketProcessor dispatches before InterfaceListeners
///   run, so the event comes before Thick Skin's varp.
/// - Wield (EquipHandler): InteractionListeners.run's InteractionEvent
///   "wield" (the item option) and "equip" (InteractionListeners.run),
///   then the equipment, then ItemEquipEvent with the item's inventory slot
///   (`item.slot`, as the original passes it).
/// - Remove (EquipHandler.unequip): ItemUnequipEvent.
/// - Use-with (InteractionListeners.run): UseWithEvent before the handler,
///   so it comes before firemaking's first message.
/// - The banker's Bank option: InteractionEvent "bank"; the bank's
///   InterfaceOpenEvent (InterfaceManager.open) after the component is
///   sent; InterfaceCloseEvent on Close.
/// - In a DarkZone (Lumbridge swamp caves, a lit candle carried) DarkZone
///   has hooked UseWithEvent too: its tinderbox task is skipped by name, and
///   the use-with it observes still runs.
async fn events_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let probes = |c: &Client, from: usize| -> Vec<String> {
        c.messages[from..]
            .iter()
            .filter(|(_, m)| m.starts_with("[event] "))
            .map(|(_, m)| m.clone())
            .collect()
    };
    let index_of = |c: &Client, from: usize, what: &str| -> Option<usize> {
        c.messages[from..]
            .iter()
            .find(|(_, m)| m == what)
            .map(|(n, _)| *n)
    };

    // probeone: a button, wield and remove, a tinderbox on logs.
    let start = [3226, 3146, 0];
    write_save(
        &players,
        "traceone",
        "probeone",
        start,
        &[(0, 1205, 1), (1, 590, 1), (2, 1511, 1)],
    );
    let (code, one) = Client::login(address, "probeone").await;
    assert_eq!(code, 2, "probeone's login");
    let mut one = one.unwrap();
    one.until(Duration::from_secs(10), "probeone's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let login_probes = probes(&one, 0);

    // ButtonClickEvent before the listener's varp.
    let from = one.messages.len();
    let frames_from = one.frames.len();
    let mut payload = ((271i32 << 16) | 5).to_be_bytes().to_vec();
    payload.extend((-1i16).to_be_bytes());
    one.send(Frame {
        opcode: 155,
        payload,
    })
    .await;
    let thick_skin = {
        let mut wire = vec![];
        updates::varp(83, 1)
            .write(Direction::ServerToClient, None, &mut wire)
            .unwrap();
        wire
    };
    let is_thick_skin = |f: &Frame| {
        let mut wire = vec![];
        f.write(Direction::ServerToClient, None, &mut wire).unwrap();
        wire == thick_skin
    };
    one.until(Duration::from_secs(10), "Thick Skin's varp", |c| {
        c.frames[frames_from..].iter().any(is_thick_skin)
    })
    .await;
    let varp_at = (frames_from..one.frames.len())
        .find(|&n| is_thick_skin(&one.frames[n]))
        .unwrap();
    let click = index_of(&one, from, "[event] ButtonClickEvent 271 5")
        .expect("the ButtonClickEvent reached the probe");
    assert!(
        click < varp_at,
        "ButtonClickEvent before the listener's varp"
    );

    // Wield: InteractionEvent "equip", the equipment, ItemEquipEvent.
    let from = one.messages.len();
    one.send(item_option2(1205, 0)).await;
    one.until(Duration::from_secs(10), "the dagger wielded", |c| {
        index_of(c, from, "[event] ItemEquipEvent 1205 0").is_some()
    })
    .await;
    let equip =
        index_of(&one, from, "[event] InteractionEvent equip").expect("the equip InteractionEvent");
    let equipped = index_of(&one, from, "[event] ItemEquipEvent 1205 0").unwrap();
    assert!(
        equip < equipped,
        "InteractionEvent equip before ItemEquipEvent"
    );
    assert!(
        one.slot_of(93, 1205).is_none(),
        "the dagger left the inventory"
    );

    // Remove (the equipment tab's weapon slot): ItemUnequipEvent.
    let from = one.messages.len();
    // IF_ACTION 81 (Remove) on the worn items 387:28, slot 3.
    one.send(frame(81, &[&sa16(3), &be16(1205), &be16(28), &be16(387)]))
        .await;
    one.until(Duration::from_secs(10), "the dagger removed", |c| {
        index_of(c, from, "[event] ItemUnequipEvent 1205 3").is_some()
    })
    .await;

    // A tinderbox on logs: UseWithEvent before firemaking's first message.
    let from = one.messages.len();
    let slot = one.slot_of(93, 590).expect("the tinderbox");
    let logs = one.slot_of(93, 1511).expect("the logs");
    one.send(use_item_on_item(590, slot, 1511, logs)).await;
    one.until_pinging(Duration::from_secs(20), "firemaking's first message", |c| {
        index_of(c, from, "You attempt to light the logs..").is_some()
    })
    .await;
    let used = index_of(&one, from, "[event] UseWithEvent 590 1511")
        .expect("the UseWithEvent reached the probe");
    let attempt = index_of(&one, from, "You attempt to light the logs..").unwrap();
    assert!(used <= attempt, "UseWithEvent before the use-with handler");
    eprintln!(
        "probeone: login told {login_probes:?}; ButtonClickEvent at frame {click} before \
         the varp at {varp_at}; equip {equip} < ItemEquipEvent {equipped}; UseWithEvent \
         {used} <= firemaking {attempt}"
    );
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // probebank: the banker's Bank option, the bank's open and close.
    let at = [3092, 3243, 0];
    write_save(&players, "traceone", "probebank", at, &[]);
    let (code, bank) = Client::login(address, "probebank").await;
    assert_eq!(code, 2, "probebank's login");
    let mut bank = bank.unwrap();
    bank.until(Duration::from_secs(10), "probebank's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let banker = |c: &Client| {
        let base = c.base?;
        c.npcs
            .actors
            .iter()
            .find(|(_, n)| {
                n.type_id == 494 && [base[0] + n.tile[0], base[1] + n.tile[1]] == [3090, 3243]
            })
            .map(|(i, _)| *i as i32)
    };
    bank.until(Duration::from_secs(15), "the banker", |c| {
        banker(c).is_some()
    })
    .await;
    let index = banker(&bank).unwrap();
    let from = bank.messages.len();
    let opened = bank.opened.len();
    bank.send(npc_option3(index)).await;
    bank.until(Duration::from_secs(15), "the bank opened", |c| {
        c.opened[opened..].iter().any(|(_, id)| *id == 762)
    })
    .await;
    bank.until(
        Duration::from_secs(5),
        "the bank's InterfaceOpenEvent",
        |c| index_of(c, from, "[event] InterfaceOpenEvent 762").is_some(),
    )
    .await;
    let interacted = index_of(&bank, from, "[event] InteractionEvent bank")
        .expect("the Bank option's InteractionEvent");
    let open_event = index_of(&bank, from, "[event] InterfaceOpenEvent 762").unwrap();
    let open_frame = bank.opened[opened..]
        .iter()
        .find(|(_, id)| *id == 762)
        .map(|(n, _)| *n)
        .unwrap();
    assert!(
        interacted < open_event,
        "InteractionEvent before the bank opens"
    );
    assert!(
        open_frame < open_event,
        "InterfaceManager.open sends the component before its InterfaceOpenEvent"
    );
    let from = bank.messages.len();
    bank.send(close_interface()).await;
    bank.until(
        Duration::from_secs(10),
        "the bank's InterfaceCloseEvent",
        |c| index_of(c, from, "[event] InterfaceCloseEvent 762").is_some(),
    )
    .await;
    eprintln!(
        "probebank: InteractionEvent bank {interacted} < InterfaceOpenEvent {open_event} \
         (the bank sent at {open_frame}); InterfaceCloseEvent on Close"
    );
    bank.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // probedark: a tinderbox on logs in a DarkZone with a lit candle.
    let cave = [3168, 9572, 0];
    write_save(
        &players,
        "traceone",
        "probedark",
        cave,
        &[(0, 590, 1), (1, 1511, 1), (2, 33, 1)],
    );
    let (code, dark) = Client::login(address, "probedark").await;
    assert_eq!(code, 2, "probedark's login");
    let mut dark = dark.unwrap();
    dark.until(Duration::from_secs(10), "probedark's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let from = dark.messages.len();
    let answer =
        |m: &str| m == "You attempt to light the logs.." || m == "You can't light a fire here.";
    dark.send(use_item_on_item(590, 0, 1511, 1)).await;
    dark.until_pinging(Duration::from_secs(20), "firemaking's answer", |c| {
        c.messages[from..].iter().any(|(_, m)| answer(m))
    })
    .await;
    let used = index_of(&dark, from, "[event] UseWithEvent 590 1511")
        .expect("the UseWithEvent in the cave");
    let (answered, text) = dark.messages[from..]
        .iter()
        .find(|(_, m)| answer(m))
        .unwrap()
        .clone();
    assert!(
        used <= answered,
        "UseWithEvent before the handler in the cave"
    );
    eprintln!("probedark: in the DarkZone the use-with still ran after the dispatch ({text:?})");
    dark.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The same scenario against an `rs09-server --world` started outside the
/// test: `RS09_LIVE_ADDRESS=127.0.0.1:PORT RS09_LIVE_SAVES=DIR cargo test
/// -p rs09-server --test live_world -- --ignored`. The world must be fresh
/// (no character logged in yet) and its saves directory DIR.
#[test]
#[ignore = "needs a running rs09-server --world (RS09_LIVE_ADDRESS, RS09_LIVE_SAVES)"]
fn running_server_scenario() {
    let (Some(address), Some(saves)) = (
        std::env::var_os("RS09_LIVE_ADDRESS"),
        std::env::var_os("RS09_LIVE_SAVES"),
    ) else {
        eprintln!("SKIPPED: set RS09_LIVE_ADDRESS and RS09_LIVE_SAVES");
        return;
    };
    let address = address.to_string_lossy().parse().expect("an address");
    let started = Instant::now();
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(drive(address, std::path::Path::new(&saves), None, None));
    eprintln!("scenario finished in {} ms", started.elapsed().as_millis());
}

// ---------------------------------------------------- packets the client sends

fn le16(v: i32) -> [u8; 2] {
    [v as u8, (v >> 8) as u8]
}
fn la16(v: i32) -> [u8; 2] {
    [(v as u8).wrapping_add(128), (v >> 8) as u8]
}
fn sa16(v: i32) -> [u8; 2] {
    [(v >> 8) as u8, (v as u8).wrapping_add(128)]
}
fn be16(v: i32) -> [u8; 2] {
    [(v >> 8) as u8, v as u8]
}
fn ib32(v: i32) -> [u8; 4] {
    [(v >> 16) as u8, (v >> 24) as u8, v as u8, (v >> 8) as u8]
}
fn ia32(v: i32) -> [u8; 4] {
    [(v >> 8) as u8, v as u8, (v >> 24) as u8, (v >> 16) as u8]
}
fn frame(opcode: u8, parts: &[&[u8]]) -> Frame {
    Frame {
        opcode,
        payload: parts.concat(),
    }
}
/// IF_ACTION (155 from the client): a component's first option.
fn button(interface: i32, child: i32) -> Frame {
    let mut payload = ((interface << 16) | child).to_be_bytes().to_vec();
    payload.extend((-1i16).to_be_bytes());
    Frame {
        opcode: 155,
        payload,
    }
}
/// IF_ON_LOC (233): a component (a spell) used on scenery.
fn spell_on_scenery(interface: i32, child: i32, id: i32, x: i32, y: i32) -> Frame {
    frame(
        233,
        &[
            &la16(y),
            &sa16(x),
            &la16(0),
            &ia32((interface << 16) | child),
            &sa16(id),
        ],
    )
}
/// IF_ON_OBJSTACK (73): a component (a spell) used on a ground item.
fn spell_on_ground(interface: i32, child: i32, item: i32, x: i32, y: i32) -> Frame {
    frame(
        73,
        &[
            &ia32((interface << 16) | child),
            &be16(y),
            &la16(item),
            &la16(x),
            &le16(-1),
        ],
    )
}
/// OBJSTACK_ACTION_1 (66): a ground item's third option, Take.
fn take(id: i32, x: i32, y: i32) -> Frame {
    frame(66, &[&le16(x), &be16(id), &la16(y)])
}
/// ITEM_ACTION_5 (135): an inventory item's fifth option (Drop).
fn item_option5(id: i32, slot: i32) -> Frame {
    frame(135, &[&sa16(id), &sa16(slot), &ib32(149 << 16)])
}
/// ITEM_ACTION_3 (153): an inventory item's third option.
fn item_option3(id: i32, slot: i32) -> Frame {
    frame(153, &[&li32(149 << 16), &le16(slot), &le16(id)])
}
/// ITEM_ACTION_2 (55): an inventory item's second option (Wield).
fn item_option2(id: i32, slot: i32) -> Frame {
    frame(55, &[&le16(id), &sa16(slot), &ia32(149 << 16)])
}
/// EXAMINE_ITEM (92) and EXAMINE_NPC (72).
fn item_examine(id: i32) -> Frame {
    frame(92, &[&la16(id)])
}
fn npc_examine(id: i32) -> Frame {
    frame(72, &[&be16(id)])
}
fn li32(v: i32) -> [u8; 4] {
    v.to_le_bytes()
}
/// SLOT_SWITCH (231): an inventory item dragged to another slot (no insert).
fn slot_switch(source: i32, dest: i32) -> Frame {
    frame(231, &[&be16(source), &li32(149 << 16), &sa16(dest), &[0]])
}
/// USE_ITEM_ON_ITEM (27): one inventory item on another.
fn use_item_on_item(used: i32, used_slot: i32, with: i32, with_slot: i32) -> Frame {
    frame(
        27,
        &[
            &be16(used_slot),
            &li32(149 << 16),
            &le16(with_slot),
            &li32(149 << 16),
            &la16(used),
            &la16(with),
        ],
    )
}
/// OBJECT_ACTION_1 (254): a scenery's first option.
fn scenery_option1(id: i32, x: i32, y: i32) -> Frame {
    frame(254, &[&le16(x), &sa16(id), &be16(y)])
}
/// OBJECT_ACTION_2 (194): a scenery's second option.
fn scenery_option2(id: i32, x: i32, y: i32) -> Frame {
    frame(194, &[&la16(y), &le16(x), &be16(id)])
}
/// OPLOCU (115): an inventory item (interface 149) used on an NPC.
fn use_with_npc(item: i32, slot: i32, npc_index: i32) -> Frame {
    frame(
        115,
        &[&ib32(149 << 16), &le16(slot), &le16(npc_index), &la16(item)],
    )
}
/// OPPLAYERU (248): an inventory item used on another player.
fn use_with_player(item: i32, slot: i32, other_index: i32) -> Frame {
    frame(
        248,
        &[
            &la16(other_index),
            &be16(item),
            &be16(slot),
            &ib32(149 << 16),
        ],
    )
}
/// OPLOCU (134): an inventory item used on a scene object.
fn use_with_scenery(item: i32, slot: i32, id: i32, x: i32, y: i32) -> Frame {
    frame(
        134,
        &[
            &sa16(x),
            &be16(item),
            &le16(y),
            &be16(slot),
            &le16(0),
            &be16(149),
            &sa16(id),
        ],
    )
}
/// Lumbridge church's altar 36972 and a tile in front of it.
const ALTAR: [i32; 2] = [3243, 3206];
const ALTAR_STAND: [i32; 2] = [3243, 3208];
/// Otto's bed (scenery 25268) in his grotto.
const OTTO_BED: [i32; 2] = [2500, 3490];
/// Sends `packet` for the NPC `find` picks (its index) and waits for
/// `done`, for an NPC that wanders. The walk to a walking NPC leads it and
/// can end a tile or two from where it then stands (or, when it walks out
/// of reach, never end), which depends only on where it happens to step.
/// So when the player has stood still for three seconds, or 20 seconds
/// passed, without `done`, the NPC is picked again where it now is and the
/// packet sent again, as a player clicks again; at most four times. Returns
/// the index of the last send.
async fn npc_action_until(
    one: &mut Client,
    what: &str,
    find: impl Fn(&Client) -> Option<i32>,
    packet: impl Fn(i32) -> Frame,
    done: impl Fn(&Client) -> bool,
) -> i32 {
    let mut ping = Instant::now();
    for attempt in 1..=4 {
        let index = find(one).unwrap_or_else(|| panic!("{}: no NPC for {what}", one.name));
        one.send(packet(index)).await;
        let sent = Instant::now();
        let (mut last, mut still) = (one.position(), Instant::now());
        while !done(one) {
            assert!(!one.closed, "{}: closed waiting for {what}", one.name);
            if sent.elapsed() > Duration::from_secs(20) || still.elapsed() > Duration::from_secs(3)
            {
                let npc_at = one
                    .base
                    .zip(one.npcs.actors.get(&(index as usize)))
                    .map(|(base, n)| [base[0] + n.tile[0], base[1] + n.tile[1], base[2]]);
                eprintln!(
                    "{}: {what} not yet after attempt {attempt} (at {:?}, NPC {index} at {npc_at:?}); the NPC is picked again",
                    one.name,
                    one.position()
                );
                break;
            }
            one.pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
            if one.position() != last {
                (last, still) = (one.position(), Instant::now());
            }
        }
        if done(one) {
            return index;
        }
    }
    panic!(
        "{}: {what} after four attempts (last texts {:?})",
        one.name,
        one.texts.iter().rev().take(8).collect::<Vec<_>>()
    );
}

/// NPC_ACTION_1 (78): an NPC's first option.
fn npc_option1(index: i32) -> Frame {
    frame(78, &[&le16(index)])
}
/// NPC_ACTION_3 (148): an NPC's third option.
fn npc_option3(index: i32) -> Frame {
    frame(148, &[&sa16(index)])
}
/// IF_ACTION with a menu opcode (155 first option, 196 second ...), a
/// component and a slot.
fn if_button(opcode: u8, interface: i32, child: i32, slot: i32) -> Frame {
    frame(
        opcode,
        &[&((interface << 16) | child).to_be_bytes(), &be16(slot)],
    )
}
/// RESUME_PAUSEBUTTON (132): Continue, or a dialogue option's component.
fn continue_option(interface: i32, child: i32) -> Frame {
    frame(132, &[&ia32((interface << 16) | child), &le16(-1)])
}
/// CLOSE_MODAL (184).
fn close_interface() -> Frame {
    frame(184, &[])
}

/// Talking and the bank: `bankone` stands in front of Draynor bank's
/// middle booth (3092,3243; the banker 494 is behind it at 3090,3243) with a
/// bronze dagger. Talk-to (NPC option 1) goes through the native
/// InteractionListeners (BankerNPC's "talk-to", its destination override,
/// the walk and the arrival), `DialogueLabeller.open` and the banker
/// conversation: the NPC's line in chatbox 241, Continue (132), the options,
/// the chosen "access" option spoken by the player, Continue, and the bank
/// (762) opens. A deposit (763:0 slot 0) moves the dagger to the bank
/// container (95), a withdraw (762:73 slot 0) brings it back, Close (184)
/// runs the captured BankClose. The banker's Bank option (3) then opens the
/// bank directly (`BankerNPC.attemptBank`).
async fn bank_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let at = [3092, 3243, 0];
    write_save(&players, "traceone", "bankone", at, &[(0, 1205, 1)]);
    let (code, one) = Client::login(address, "bankone").await;
    assert_eq!(code, 2, "bankone's login");
    let mut one = one.unwrap();
    one.until(Duration::from_secs(10), "bankone's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let banker = |c: &Client| {
        let base = c.base?;
        c.npcs
            .actors
            .iter()
            .find(|(_, n)| {
                n.type_id == 494 && [base[0] + n.tile[0], base[1] + n.tile[1]] == [3090, 3243]
            })
            .map(|(i, _)| *i as i32)
    };
    one.until(
        Duration::from_secs(15),
        "the banker behind the booth",
        |c| banker(c).is_some(),
    )
    .await;
    let index = banker(&one).unwrap();
    let said = |c: &Client, from: usize, what: &str| {
        c.texts[from..].iter().any(|(_, _, t)| t.contains(what))
    };

    // Talk-to: the banker's greeting.
    let from = one.texts.len();
    one.send(npc_option1(index)).await;
    one.until(Duration::from_secs(15), "the banker's greeting", |c| {
        said(
            c,
            from,
            "Good day, would you like to access your bank account?",
        )
    })
    .await;
    let greeting = one.texts[from..]
        .iter()
        .find(|(_, _, t)| t.contains("Good day"))
        .map(|(_, p, _)| *p)
        .unwrap();
    assert_eq!(
        greeting >> 16,
        241,
        "a one-line NPC dialogue is chatbox 241"
    );
    // Continue: the options.
    let from = one.texts.len();
    one.send(continue_option(241, 5)).await;
    one.until(Duration::from_secs(10), "the banker's options", |c| {
        said(c, from, "I'd like to access my bank account please.")
    })
    .await;
    let access = one.texts[from..]
        .iter()
        .find(|(_, _, t)| t.contains("I'd like to access my bank account please."))
        .map(|(_, p, _)| *p)
        .unwrap();
    let options: Vec<&str> = one.texts[from..]
        .iter()
        .map(|(_, _, t)| t.as_str())
        .collect();
    eprintln!(
        "bankone: banker options {options:?} (access at {}:{})",
        access >> 16,
        access & 0xffff
    );
    // The chosen option: the player speaks it.
    let from = one.texts.len();
    one.send(continue_option(access >> 16, access & 0xffff))
        .await;
    one.until(Duration::from_secs(10), "the player's spoken option", |c| {
        said(c, from, "I'd like to access my bank account please.")
    })
    .await;
    // Continue: the bank opens.
    let opened = one.opened.len();
    one.send(continue_option(64, 5)).await;
    one.until(Duration::from_secs(10), "the bank interface", |c| {
        c.opened[opened..].iter().any(|(_, id)| *id == 762)
    })
    .await;
    eprintln!("bankone: talked to the banker, the conversation opened the bank");

    // Deposit one dagger (the side inventory 763:0, slot 0).
    one.send(if_button(155, 763, 0, 0)).await;
    one.until(Duration::from_secs(10), "the dagger in the bank", |c| {
        c.slot_of(95, 1205).is_some() && c.slot_of(93, 1205).is_none()
    })
    .await;
    // Withdraw it (the bank's items 762:73).
    let slot = one.slot_of(95, 1205).unwrap();
    one.send(if_button(155, 762, 73, slot)).await;
    one.until(
        Duration::from_secs(10),
        "the dagger back in the inventory",
        |c| c.slot_of(93, 1205).is_some() && c.slot_of(95, 1205).is_none(),
    )
    .await;
    // Close: BankClose (the side tab closed, script 571), then the bank.
    let from = one.frames.len();
    one.send(close_interface()).await;
    one.until(Duration::from_secs(10), "the bank closed", |c| {
        c.frames[from..].iter().any(|f| {
            matches!(
                updates::ServerUpdate::decode(f),
                Ok(Some(updates::ServerUpdate::RunClientScript { id: 571, .. }))
            )
        })
    })
    .await;
    eprintln!("bankone: deposited and withdrew the dagger, closed the bank");

    // The banker's Bank option: BankerNPC.attemptBank opens the bank.
    let opened = one.opened.len();
    one.send(npc_option3(index)).await;
    one.until(
        Duration::from_secs(15),
        "the bank from the Bank option",
        |c| c.opened[opened..].iter().any(|(_, id)| *id == 762),
    )
    .await;
    one.send(close_interface()).await;
    one.pump(Duration::from_secs(1)).await;
    eprintln!("bankone: the banker's Bank option opened the bank");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// A bank booth (`BankBoothListener`'s `defineInteraction` metadata):
/// `boothone` stands two tiles east of Draynor bank's booth 2213 at
/// (3091,3243) with a bronze dagger. Use-quickly (the booth's second
/// option) answers true in processSceneryAction; InteractionListeners.run
/// installs the interaction script on the player's script processor and
/// runs the empty movement pulse; the processor walks the player in reach
/// (distance 1, line of sight), faces the booth and executes the handler
/// (`quickBankBoothUse`): the bank (762) opens. A deposit and a withdraw
/// go through the bank as for the banker.
async fn booth_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_save(
        &players,
        "traceone",
        "boothone",
        [3093, 3243, 0],
        &[(0, 1205, 1)],
    );
    let (code, one) = Client::login(address, "boothone").await;
    assert_eq!(code, 2, "boothone's login");
    let mut one = one.unwrap();
    one.until(Duration::from_secs(10), "boothone's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let opened = one.opened.len();
    one.send(scenery_option2(2213, 3091, 3243)).await;
    one.until(Duration::from_secs(15), "the bank from the booth", |c| {
        c.opened[opened..].iter().any(|(_, id)| *id == 762)
    })
    .await;
    let at = one.position();
    assert_eq!(
        (at[0] - 3091).abs() + (at[1] - 3243).abs(),
        1,
        "boothone used the booth from a cardinal neighbour, at {at:?}"
    );
    eprintln!("boothone: Use-quickly on the booth opened the bank from {at:?}");
    // Deposit the dagger (763:0 slot 0), withdraw it (762:73).
    one.send(if_button(155, 763, 0, 0)).await;
    one.until(Duration::from_secs(10), "the dagger in the bank", |c| {
        c.slot_of(95, 1205).is_some() && c.slot_of(93, 1205).is_none()
    })
    .await;
    let slot = one.slot_of(95, 1205).unwrap();
    one.send(if_button(155, 762, 73, slot)).await;
    one.until(
        Duration::from_secs(10),
        "the dagger back in the inventory",
        |c| c.slot_of(93, 1205).is_some() && c.slot_of(95, 1205).is_none(),
    )
    .await;
    one.send(close_interface()).await;
    one.pump(Duration::from_secs(1)).await;
    eprintln!("boothone: deposited and withdrew at the booth");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// A bank chest (`BankChestListener`): `chestone` stands two tiles west of
/// Castle Wars' chest 4483 at (2445,3083); its first option ("Use") runs
/// the chest's interaction script, which opens the bank.
async fn chest_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_save(
        &players,
        "traceone",
        "chestone",
        [2443, 3083, 0],
        &[(0, 1205, 1)],
    );
    let (code, one) = Client::login(address, "chestone").await;
    assert_eq!(code, 2, "chestone's login");
    let mut one = one.unwrap();
    one.until(Duration::from_secs(10), "chestone's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let opened = one.opened.len();
    one.send(scenery_option1(4483, 2445, 3083)).await;
    one.until(Duration::from_secs(15), "the bank from the chest", |c| {
        c.opened[opened..].iter().any(|(_, id)| *id == 762)
    })
    .await;
    eprintln!(
        "chestone: the bank chest opened the bank from {:?}",
        one.position()
    );
    one.send(if_button(155, 763, 0, 0)).await;
    one.until(Duration::from_secs(10), "the dagger in the bank", |c| {
        c.slot_of(95, 1205).is_some() && c.slot_of(93, 1205).is_none()
    })
    .await;
    one.send(close_interface()).await;
    one.pump(Duration::from_secs(1)).await;
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// A deposit box (`BankDepositBoxListener`, `BankDepositBoxInterface`):
/// `depositone` stands near Draynor's deposit box 9398 at (3094,3240) with
/// a bronze dagger and 50 coins. "Deposit" runs the interaction script:
/// interface 11 opens with its title (onOpen), the tabs are removed and the
/// inventory is rendered by `InterfaceContainer.generateItems` (client
/// script 150, the settings and the container -1/-2 under a key from 600).
/// Deposit-1 (155) moves the dagger to the bank and redraws the box under a
/// new key without it; Deposit-X (234) asks for an amount, deposits 20
/// coins and its after body redraws the box with 30; Deposit-All (199)
/// takes the rest. Close runs the box's close event (the default tabs
/// again). The booth then shows the dagger and all 50 coins in the bank.
async fn deposit_box_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_save(
        &players,
        "traceone",
        "depositone",
        [3092, 3241, 0],
        &[(0, 1205, 1), (1, 995, 50)],
    );
    let (code, one) = Client::login(address, "depositone").await;
    assert_eq!(code, 2, "depositone's login");
    let mut one = one.unwrap();
    one.until(Duration::from_secs(10), "depositone's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    // The box's rendered containers (keys from 600): the newest key's items.
    let newest = |c: &Client| {
        c.containers
            .iter()
            .filter(|(k, _)| **k >= 600)
            .max_by_key(|(k, _)| **k)
            .map(|(k, slots)| (*k, slots.values().copied().collect::<Vec<_>>()))
    };
    let opened = one.opened.len();
    let texts = one.texts.len();
    one.send(scenery_option1(9398, 3094, 3240)).await;
    one.until(Duration::from_secs(15), "the deposit box", |c| {
        c.opened[opened..].iter().any(|(_, id)| *id == 11)
            && newest(c).is_some_and(|(_, items)| items.contains(&(1205, 1)))
    })
    .await;
    let title = one.texts[texts..]
        .iter()
        .find(|(_, pointer, _)| *pointer == (11 << 16) | 12)
        .map(|(_, _, t)| t.clone())
        .expect("BankDepositBoxInterface's onOpen title (11:12)");
    assert!(
        title.starts_with("The Bank of ") && title.ends_with(" - Deposit Box"),
        "the deposit box title: {title:?}"
    );
    let (first, _) = newest(&one).unwrap();
    eprintln!(
        "depositone: the deposit box opened ({title:?}), the inventory rendered under key {first}"
    );
    // Deposit-1 of the dagger (slot 0): the world task, then the redraw.
    one.send(if_button(155, 11, 15, 0)).await;
    one.until(
        Duration::from_secs(10),
        "the box redrawn without the dagger",
        |c| {
            c.slot_of(93, 1205).is_none()
                && newest(c).is_some_and(|(k, items)| {
                    k > first
                        && !items.iter().any(|(id, _)| *id == 1205)
                        && items.contains(&(995, 50))
                })
        },
    )
    .await;
    let (second, _) = newest(&one).unwrap();
    // Deposit-X of the coins (slot 1): the amount prompt, 20, the after body.
    let from = one.frames.len();
    one.send(if_button(234, 11, 15, 1)).await;
    one.until(Duration::from_secs(10), "the amount prompt", |c| {
        c.frames[from..].iter().any(|f| {
            matches!(
                updates::ServerUpdate::decode(f),
                Ok(Some(updates::ServerUpdate::RunClientScript {
                    id: 108 | 109,
                    ..
                }))
            )
        })
    })
    .await;
    one.send(frame(23, &[&20i32.to_be_bytes()])).await;
    one.until(
        Duration::from_secs(10),
        "20 coins deposited, the box redrawn",
        |c| {
            c.slot_of(93, 995)
                .is_some_and(|s| c.containers[&93][&s].1 == 30)
                && newest(c).is_some_and(|(k, items)| k > second && items.contains(&(995, 30)))
        },
    )
    .await;
    // Deposit-All of the rest (slot 1).
    one.send(if_button(199, 11, 15, 1)).await;
    one.until(Duration::from_secs(10), "the coins deposited", |c| {
        c.slot_of(93, 995).is_none()
    })
    .await;
    // Close: the close event opens the default tabs (the inventory tab 149).
    let opened = one.opened.len();
    one.send(close_interface()).await;
    one.until(Duration::from_secs(10), "the default tabs again", |c| {
        c.opened[opened..].iter().any(|(_, id)| *id == 149)
    })
    .await;
    eprintln!(
        "depositone: Deposit-1, Deposit-X (20) and Deposit-All, each redrawn; closed the box"
    );
    // The booth (3091,3243): both are in the bank.
    let opened = one.opened.len();
    one.send(scenery_option2(2213, 3091, 3243)).await;
    one.until(Duration::from_secs(15), "the bank with the deposits", |c| {
        c.opened[opened..].iter().any(|(_, id)| *id == 762)
            && c.slot_of(95, 1205).is_some()
            && c.slot_of(95, 995).is_some()
    })
    .await;
    assert_eq!(
        one.containers[&95][&one.slot_of(95, 995).unwrap()].1,
        50,
        "all 50 coins in the bank"
    );
    one.send(close_interface()).await;
    one.pump(Duration::from_secs(1)).await;
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The deposit box at the top of Lumbridge castle (36788 at (3210,3216,2)),
/// where the owner's client was disconnected on Deposit: `lumbydeposit`
/// stands in the bank room with a bronze dagger and 50 coins. Deposit opens
/// interface 11 with the inventory rendered, Deposit-1 moves the dagger to
/// the bank and redraws the box, Close opens the default tabs, and the
/// session stays open throughout.
async fn lumbridge_deposit_box_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_save(
        &players,
        "traceone",
        "lumbydeposit",
        [3209, 3218, 2],
        &[(0, 1205, 1), (1, 995, 50)],
    );
    let (code, one) = Client::login(address, "lumbydeposit").await;
    assert_eq!(code, 2, "lumbydeposit's login");
    let mut one = one.unwrap();
    one.until(Duration::from_secs(10), "lumbydeposit's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let newest = |c: &Client| {
        c.containers
            .iter()
            .filter(|(k, _)| **k >= 600)
            .max_by_key(|(k, _)| **k)
            .map(|(k, slots)| (*k, slots.values().copied().collect::<Vec<_>>()))
    };
    let opened = one.opened.len();
    one.send(scenery_option1(36788, 3210, 3216)).await;
    one.until_pinging(Duration::from_secs(15), "the Lumbridge deposit box", |c| {
        c.opened[opened..].iter().any(|(_, id)| *id == 11)
            && newest(c).is_some_and(|(_, items)| items.contains(&(1205, 1)))
    })
    .await;
    let (first, _) = newest(&one).unwrap();
    eprintln!("lumbydeposit: the Lumbridge deposit box opened, key {first}");
    one.send(if_button(155, 11, 15, 0)).await;
    one.until_pinging(
        Duration::from_secs(10),
        "the box redrawn without the dagger",
        |c| {
            c.slot_of(93, 1205).is_none()
                && newest(c)
                    .is_some_and(|(k, items)| k > first && !items.iter().any(|(id, _)| *id == 1205))
        },
    )
    .await;
    let opened = one.opened.len();
    one.send(close_interface()).await;
    one.until_pinging(Duration::from_secs(10), "the default tabs again", |c| {
        c.opened[opened..].iter().any(|(_, id)| *id == 149)
    })
    .await;
    one.pump(Duration::from_secs(1)).await;
    assert!(!one.closed, "lumbydeposit's session stays open");
    eprintln!("lumbydeposit: deposited the dagger at Lumbridge's box and closed it");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// What the bank booths, chests and deposit boxes refuse, as the original:
/// an ultimate ironman (`ironManMode` 3) gets "You can't do that as an
/// Ironman." from the booth's Use-quickly, the deposit box and the chest,
/// and none opens; a character with an active bank PIN reaches the booth
/// and its bank opens, as `BankContainer.open` does in a development world
/// (`!isUnlocked() && !isDevMode()`; the test world's configuration has
/// `dev = true`, so the PIN entry interface, a named refusal, is not
/// reached here);
/// a player who walks away before reaching the booth gets no bank; and the
/// chat bar's Report Abuse (751:27, `MainGameInterface.openReport`) stays a
/// refusal: interface 553 does not open.
async fn bank_refusals_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let login = |name: &'static str| async move {
        let (code, client) = Client::login(address, name).await;
        assert_eq!(code, 2, "{name}'s login");
        let mut client = client.unwrap();
        client
            .until(Duration::from_secs(10), "the rebuild", |c| {
                c.base.is_some() && !c.updates.is_empty()
            })
            .await;
        client
    };
    let ironman = |save: &mut Value| {
        save["ironManMode"] = Value::String("3".into());
    };
    let refused = "You can't do that as an Ironman.";
    let told = |c: &Client, from: usize| c.messages[from..].iter().any(|(_, m)| m == refused);

    // The ultimate ironman at the booth and the deposit box.
    write_save_with(
        &players,
        "traceone",
        "ironone",
        [3093, 3243, 0],
        &[(0, 1205, 1)],
        ironman,
    );
    let mut one = login("ironone").await;
    for (option, what, interface) in [
        (scenery_option2(2213, 3091, 3243), "the booth", 762),
        (scenery_option1(9398, 3094, 3240), "the deposit box", 11),
    ] {
        let (opened, from) = (one.opened.len(), one.messages.len());
        one.send(option).await;
        one.until(Duration::from_secs(15), "the ironman message", |c| {
            told(c, from)
        })
        .await;
        one.pump(Duration::from_secs(1)).await;
        assert!(
            !one.opened[opened..].iter().any(|(_, id)| *id == interface),
            "{what} opened {interface} for an ultimate ironman"
        );
        eprintln!("ironone: {what} refused the ultimate ironman");
    }
    one.writer.close(1000, "logout").await.unwrap();
    // The ultimate ironman at the chest.
    write_save_with(
        &players,
        "traceone",
        "ironchest",
        [2443, 3083, 0],
        &[],
        ironman,
    );
    let mut one = login("ironchest").await;
    let (opened, from) = (one.opened.len(), one.messages.len());
    one.send(scenery_option1(4483, 2445, 3083)).await;
    one.until(Duration::from_secs(15), "the ironman message", |c| {
        told(c, from)
    })
    .await;
    one.pump(Duration::from_secs(1)).await;
    assert!(
        !one.opened[opened..].iter().any(|(_, id)| *id == 762),
        "the chest opened the bank for an ultimate ironman"
    );
    eprintln!("ironchest: the chest refused the ultimate ironman");
    one.writer.close(1000, "logout").await.unwrap();

    // An active bank PIN at the booth in a development world: the bank opens.
    write_save_with(
        &players,
        "traceone",
        "pinone",
        [3093, 3243, 0],
        &[],
        |save| {
            save["bankPinManager"] =
                serde_json::json!({"pin": "1234", "longRecovery": false, "status": "2"});
        },
    );
    let mut one = login("pinone").await;
    let opened = one.opened.len();
    one.send(scenery_option2(2213, 3091, 3243)).await;
    one.until(
        Duration::from_secs(15),
        "the bank in a development world",
        |c| c.opened[opened..].iter().any(|(_, id)| *id == 762),
    )
    .await;
    one.send(close_interface()).await;
    one.pump(Duration::from_secs(1)).await;
    eprintln!(
        "pinone: an active PIN, dev = true: the bank opened as the original's isDevMode skip"
    );
    one.writer.close(1000, "logout").await.unwrap();

    // Walking away before arrival, then Report Abuse.
    write_save(&players, "traceone", "walkone", [3093, 3243, 0], &[]);
    let mut one = login("walkone").await;
    let opened = one.opened.len();
    one.send(scenery_option2(2213, 3091, 3243)).await;
    one.send(actions::worldspace_walk(3094, 3245, false)).await;
    one.until(Duration::from_secs(10), "walkone walked away", |c| {
        c.position() == [3094, 3245, 0]
    })
    .await;
    one.pump(Duration::from_secs(4)).await;
    assert!(
        !one.opened[opened..].iter().any(|(_, id)| *id == 762),
        "the booth opened the bank after the player walked away"
    );
    assert_eq!(
        one.position(),
        [3094, 3245, 0],
        "walkone stayed where it walked"
    );
    eprintln!("walkone: walked away from the booth before arriving; no bank");
    let opened = one.opened.len();
    one.send(if_button(155, 751, 27, -1)).await;
    one.pump(Duration::from_secs(3)).await;
    assert!(
        !one.opened[opened..].iter().any(|(_, id)| *id == 553),
        "Report Abuse opened 553 (its close event is not bound)"
    );
    eprintln!("walkone: Report Abuse stayed refused (no 553)");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// A ported content dialogue (world/content, docs/donie-dialogue.md):
/// `donieone` stands near Donie (2238, who wanders around 3219,3247 in
/// Lumbridge). Talk-to goes through NPCTalkListener to
/// `DialogueInterpreter.open(2238, npc)`, which finds the DonieDialogue
/// prototype `Live::install_ported` registered at boot; its handle opens
/// the DialogueLabeller conversation: the greeting (241), Continue, the
/// three options (230), "How are you today?" spoken by the player (64),
/// Continue, Donie's two-line answer (242) naming the world (the
/// configuration's SERVER_NAME through `GameWorld.settings?.name`), the rest
/// of the section to its last line, and the Continue after it that closes
/// the chatbox (CloseInterface) with nothing more said.
async fn donie_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_save(&players, "traceone", "donieone", [3221, 3247, 0], &[]);
    let (code, one) = Client::login(address, "donieone").await;
    assert_eq!(code, 2, "donieone's login");
    let mut one = one.unwrap();
    one.until(Duration::from_secs(10), "donieone's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let donie = |c: &Client| {
        c.npcs
            .actors
            .iter()
            .find(|(_, n)| n.type_id == 2238)
            .map(|(i, _)| *i as i32)
    };
    one.until(Duration::from_secs(15), "Donie in view", |c| {
        donie(c).is_some()
    })
    .await;
    let said = |c: &Client, from: usize, what: &str| {
        c.texts[from..].iter().any(|(_, _, t)| t.contains(what))
    };
    let at = |c: &Client, from: usize, what: &str| {
        c.texts[from..]
            .iter()
            .find(|(_, _, t)| t.contains(what))
            .map(|(_, p, _)| *p)
            .unwrap()
    };

    // Talk-to: the greeting, a one-line NPC dialogue. Donie wanders: a walk
    // that ends without reaching him clicks him again (npc_action_until).
    let from = one.texts.len();
    npc_action_until(&mut one, "Donie's greeting", donie, npc_option1, |c| {
        said(c, from, "Hello there, can I help you?")
    })
    .await;
    assert_eq!(
        at(&one, from, "Hello there") >> 16,
        241,
        "the greeting is chatbox 241"
    );
    // Continue: the three options.
    let from = one.texts.len();
    one.send(continue_option(241, 5)).await;
    one.until(Duration::from_secs(10), "Donie's options", |c| {
        said(c, from, "How are you today?")
    })
    .await;
    for option in ["Where am I?", "Your shoe lace is untied."] {
        assert!(said(&one, from, option), "the option {option:?}");
    }
    let how = at(&one, from, "How are you today?");
    assert_eq!(how >> 16, 230, "three options are chatbox 230");
    // The chosen option: the player speaks it.
    let from = one.texts.len();
    one.send(continue_option(how >> 16, how & 0xffff)).await;
    one.until(Duration::from_secs(10), "the player's question", |c| {
        said(c, from, "How are you today?")
    })
    .await;
    assert_eq!(
        at(&one, from, "How are you today?") >> 16,
        64,
        "the player's line is chatbox 64"
    );
    // Continue: Donie's two-line answer, the world's name on its second line.
    let from = one.texts.len();
    one.send(continue_option(64, 5)).await;
    one.until(Duration::from_secs(10), "Donie's answer", |c| {
        said(c, from, "this fine day.")
    })
    .await;
    assert!(said(
        &one,
        from,
        "Aye, not too bad thank you. Lovely weather in"
    ));
    let line = one.texts[from..]
        .iter()
        .find(|(_, _, t)| t.contains("this fine day."))
        .map(|(_, p, t)| (*p, t.clone()))
        .unwrap();
    assert_eq!(line.0 >> 16, 242, "a two-line NPC dialogue is chatbox 242");
    eprintln!("donieone: Donie said {:?}", line.1);
    // GameWorld.settings?.name is the configuration's SERVER_NAME (world.name).
    // The template's name is "2009Scape", Donie's own default too: the corpus
    // (serverName "Gielinor") is what tells the two apart.
    let (_, data) = inputs().unwrap();
    let configuration =
        rs09_server::config::Configuration::load(&data.join("worldprops/default.conf")).unwrap();
    let server_name = configuration.constants()["SERVER_NAME"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(line.1, format!("{server_name} this fine day."));
    // The rest of the section, one Continue each, to its end.
    for (said_now, chatbox) in [
        ("Weather?", 64),
        ("Yes weather, you know.", 241),
        ("moisture, wind velocity, and barometric pressure.", 243),
        ("...", 64),
        ("Not just a pretty face eh? Ha ha ha.", 241),
    ] {
        let last = one.texts.last().map_or(0, |(_, p, _)| *p);
        let from = one.texts.len();
        one.send(continue_option(last >> 16, 5)).await;
        one.until(Duration::from_secs(10), said_now, |c| {
            c.texts[from..].iter().any(|(_, _, t)| t == said_now)
        })
        .await;
        assert_eq!(
            at(&one, from, said_now) >> 16,
            chatbox,
            "{said_now:?}'s chatbox"
        );
    }
    // The last Continue ends the conversation: the labeller hits no further
    // stage and the interpreter closes the chatbox; nothing more is said.
    let (frames, texts) = (one.frames.len(), one.texts.len());
    one.send(continue_option(241, 5)).await;
    one.pump(Duration::from_secs(2)).await;
    let after: Vec<i32> = one.frames[frames..]
        .iter()
        .map(|f| i32::from(f.opcode))
        .collect();
    assert!(
        after.contains(&149),
        "the end closes the chatbox (CloseInterface, 149): frames {after:?}"
    );
    assert_eq!(one.texts.len(), texts, "nothing is said after the end");
    one.send(close_interface()).await;
    one.pump(Duration::from_secs(1)).await;
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// When `name`'s save was last written, if there is one: taken just before
/// a logout for [`logout_save`]. The saver writes each save to a `.tmp`
/// file and renames it, so every write has a new time even when its text
/// is the same as the last one's.
fn save_stamp(players: &std::path::Path, name: &str) -> Option<std::time::SystemTime> {
    std::fs::metadata(players.join(format!("{name}.json")))
        .and_then(|m| m.modified())
        .ok()
}

/// `name`'s save once the logout's save is on disk: a save written after
/// `before` (taken with [`save_stamp`] before the logout) that `ok`
/// accepts, waited for at most 30 s. The logout's save is built on the
/// worker and written by the saver thread, and a 50-tick autosave of the
/// same character can already be on disk, so a fixed sleep can read that
/// autosave instead. `watcher`, a client still logged in, is pumped
/// (pinging) while it waits.
async fn logout_save(
    players: &std::path::Path,
    name: &str,
    before: Option<std::time::SystemTime>,
    what: &str,
    mut watcher: Option<&mut Client>,
    ok: impl Fn(&Value) -> bool,
) -> Value {
    let end = Instant::now() + Duration::from_secs(30);
    let mut ping = Instant::now();
    loop {
        let written = save_stamp(players, name);
        let text = std::fs::read_to_string(players.join(format!("{name}.json"))).ok();
        if written.is_some()
            && written != before
            && let Some(text) = &text
            && let Ok(save) = serde_json::from_str::<Value>(text)
            && ok(&save)
        {
            return save;
        }
        assert!(
            Instant::now() < end,
            "{name}'s logout save with {what} not written in 30 s; the save on disk: {}",
            text.as_deref()
                .map_or("none".into(), |t| t.chars().take(2000).collect::<String>())
        );
        match watcher.as_deref_mut() {
            Some(client) => {
                client
                    .pump_pinging(&mut ping, Duration::from_millis(200))
                    .await
            }
            None => tokio::time::sleep(Duration::from_millis(200)).await,
        }
    }
}

/// What one step of a scripted conversation sends (the tutor scenarios).
#[derive(Clone, Copy)]
enum Press {
    /// Talk-to (NPC_ACTION_1) on the NPC.
    Talk,
    /// Continue on the chatbox the last line was sent to.
    Next,
    /// The option with this text on the options chatbox just shown.
    Pick(&'static str),
}

/// A character made from traceone's save at `at` (with `inventory` and a
/// further edit of its save), logged in and rebuilt, with an NPC of type
/// `npc` in view: the client and that NPC's index.
async fn near_npc(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
    name: &str,
    at: [i32; 3],
    inventory: &[(i32, i32, i32)],
    edit: impl FnOnce(&mut Value),
    npc: i32,
) -> (Client, i32) {
    near_npc_of(address, saves, name, at, inventory, edit, &[npc]).await
}

/// Talk-to on an NPC of the types `ids`, waiting for a line containing
/// `expect` on `chatbox`. Each of `npc_action_until`'s attempts picks the
/// next of the NPCs in view, nearest first: an NPC that has wandered where
/// the walk cannot reach (behind a wall or a closed door, as Lumbridge's men
/// do over a long run) is not clicked four times over.
async fn talk_to_any(one: &mut Client, ids: &[i32], expect: &str, chatbox: i32) {
    let from = one.texts.len();
    let attempt = std::cell::Cell::new(0usize);
    npc_action_until(
        one,
        &format!("Talk-to's {expect:?}"),
        |c| {
            let n = attempt.replace(attempt.get() + 1);
            let near = nearest_npcs(c, ids);
            (!near.is_empty()).then(|| near[n % near.len()].0 as i32)
        },
        npc_option1,
        |c| c.texts[from..].iter().any(|(_, _, t)| t.contains(expect)),
    )
    .await;
    let at = one.texts[from..]
        .iter()
        .find(|(_, _, t)| t.contains(expect))
        .map(|(_, p, _)| *p)
        .unwrap();
    assert_eq!(at >> 16, chatbox, "{}: {expect:?}'s chatbox", one.name);
}

/// [`near_npc`] for an NPC of any of the types `ids`: the nearest one's
/// index.
async fn near_npc_of(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
    name: &str,
    at: [i32; 3],
    inventory: &[(i32, i32, i32)],
    edit: impl FnOnce(&mut Value),
    ids: &[i32],
) -> (Client, i32) {
    write_save_with(
        &saves.join("players"),
        "traceone",
        name,
        at,
        inventory,
        edit,
    );
    let mut one = enter(address, name).await;
    let find = move |c: &Client| {
        c.npcs
            .actors
            .iter()
            .find(|(_, n)| ids.contains(&n.type_id))
            .map(|(i, _)| *i as i32)
    };
    one.until(Duration::from_secs(15), "the NPC in view", |c| {
        find(c).is_some()
    })
    .await;
    let index = find(&one).unwrap();
    (one, index)
}

/// One step: sends `press`, waits for a line containing `expect` and checks
/// the chatbox it was sent to (241-244 an NPC's or an item message's 1-4
/// lines, 64-67 the player's, 224 + 2 * n n options).
async fn converse(one: &mut Client, npc: i32, press: Press, expect: &str, chatbox: i32) {
    let frame = match press {
        // Most tutors (4899, 4900, 4903, the woodsman 4906, the guide 2244)
        // walk: Talk-to is sent again to the same NPC where it now stands
        // when the walk to it ends short (`npc_action_until`).
        Press::Talk => {
            let from = one.texts.len();
            npc_action_until(
                one,
                &format!("Talk-to's {expect:?}"),
                |_| Some(npc),
                npc_option1,
                |c| c.texts[from..].iter().any(|(_, _, t)| t.contains(expect)),
            )
            .await;
            let at = one.texts[from..]
                .iter()
                .find(|(_, _, t)| t.contains(expect))
                .map(|(_, p, _)| *p)
                .unwrap();
            assert_eq!(at >> 16, chatbox, "{}: {expect:?}'s chatbox", one.name);
            return;
        }
        Press::Next => {
            let last = one.texts.last().map_or(0, |(_, p, _)| *p);
            continue_option(last >> 16, 5)
        }
        Press::Pick(option) => {
            let at = one
                .texts
                .iter()
                .rev()
                .find(|(_, _, t)| t == option)
                .map(|(_, p, _)| *p)
                .unwrap_or_else(|| panic!("{}: no option {option:?} shown", one.name));
            continue_option(at >> 16, at & 0xffff)
        }
    };
    let from = one.texts.len();
    one.send(frame).await;
    one.until_pinging(Duration::from_secs(20), expect, |c| {
        c.texts[from..].iter().any(|(_, _, t)| t.contains(expect))
    })
    .await;
    let at = one.texts[from..]
        .iter()
        .find(|(_, _, t)| t.contains(expect))
        .map(|(_, p, _)| *p)
        .unwrap();
    assert_eq!(at >> 16, chatbox, "{}: {expect:?}'s chatbox", one.name);
}

/// The texts last sent to `interface`'s children `children` since `from`.
fn sent_lines(
    one: &Client,
    from: usize,
    interface: i32,
    children: std::ops::Range<i32>,
) -> Vec<String> {
    children
        .map(|child| {
            one.texts[from..]
                .iter()
                .rev()
                .find(|(_, p, _)| *p == interface << 16 | child)
                .map(|(_, _, t)| t.clone())
                .unwrap_or_else(|| panic!("{}: nothing sent to {interface}:{child}", one.name))
        })
        .collect()
}

/// The texts sent since `from`.
fn said_since(one: &Client, from: usize) -> Vec<String> {
    one.texts[from..]
        .iter()
        .map(|(_, _, t)| t.clone())
        .collect()
}

/// The Continue that ends a conversation: the interpreter closes the
/// chatbox (CloseInterface, 149) and nothing more is said. Then logs out.
async fn conversation_ends(mut one: Client) {
    let last = one.texts.last().map_or(0, |(_, p, _)| *p);
    let (frames, texts) = (one.frames.len(), one.texts.len());
    one.send(continue_option(last >> 16, 5)).await;
    one.pump(Duration::from_secs(2)).await;
    let after: Vec<i32> = one.frames[frames..]
        .iter()
        .map(|f| i32::from(f.opcode))
        .collect();
    assert!(
        after.contains(&149),
        "{}: the end closes the chatbox (149): frames {after:?}",
        one.name
    );
    assert_eq!(
        one.texts.len(),
        texts,
        "{}: nothing is said after the end",
        one.name
    );
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The Lumbridge skill tutors without items (world/content/lumbridge,
/// docs/lumbridge-tutors.md): a new character beside each, Talk-to through
/// NPCTalkListener to the ported DialoguePlugin `Live::install_ported`
/// registered, one main branch walked to its end. The fishing tutor (4901):
/// the fish menu, small net fishing and its item messages, back to the menu,
/// goodbye. The mining tutor (4902): the quests answer (the player's line
/// keeps the original's "Are there are"), goodbye. The cooking tutor (4899):
/// the food menu, the pie's double item messages and lines, back, goodbye.
/// The crafting tutor (4900, upstairs in the castle): the whole dialogue.
/// The prayer tutor (4903): the tips, whose first line names the player.
/// None gives an item: each inventory is unchanged.
async fn skill_tutors_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    use Press::{Next, Pick, Talk};
    let menu4 = 232;
    let menu3 = 230;

    let (mut one, npc) = near_npc(
        address,
        saves,
        "fishtutor",
        [3244, 3157, 0],
        &[],
        |_| {},
        4901,
    )
    .await;
    converse(&mut one, npc, Talk, "Tell me about different fish.", menu4).await;
    converse(
        &mut one,
        npc,
        Pick("Tell me about different fish."),
        "Tell me about different fish.",
        64,
    )
    .await;
    converse(&mut one, npc, Next, "Rod and Fly Fishing", menu4).await;
    converse(
        &mut one,
        npc,
        Pick("Small Net Fish"),
        "Ahoy, small net fishin'",
        // One string wider than the line: wrapped onto 242 (the original's
        // 241 with the wrap off, docs/dialogue-line-wrap.md).
        242,
    )
    .await;
    converse(&mut one, npc, Next, "Shrimps and anchovies", 242).await;
    converse(&mut one, npc, Next, "Small Net Fish", menu4).await;
    converse(
        &mut one,
        npc,
        Pick("Tell me about..."),
        "Where and what should I fish?",
        menu4,
    )
    .await;
    converse(&mut one, npc, Pick("Goodbye."), "Goodbye.", 64).await;
    assert_eq!(
        one.containers.get(&93).map_or(0, |c| c.len()),
        0,
        "no item from the fishing tutor"
    );
    conversation_ends(one).await;

    let (mut one, npc) = near_npc(
        address,
        saves,
        "minetutor",
        [3227, 3148, 0],
        &[],
        |_| {},
        4902,
    )
    .await;
    converse(
        &mut one,
        npc,
        Talk,
        "Are there any mining related quests?",
        menu3,
    )
    .await;
    converse(
        &mut one,
        npc,
        Pick("Are there any mining related quests?"),
        "Are there are mining related quests?",
        64,
    )
    .await;
    converse(&mut one, npc, Next, "speak to Doric", 243).await;
    converse(
        &mut one,
        npc,
        Next,
        "Can you teach me the basics of mining please?",
        menu3,
    )
    .await;
    converse(&mut one, npc, Pick("Goodbye."), "Goodbye.", 64).await;
    conversation_ends(one).await;

    let (mut one, npc) = near_npc(
        address,
        saves,
        "cooktutor",
        [3231, 3198, 0],
        &[],
        |_| {},
        4899,
    )
    .await;
    converse(
        &mut one,
        npc,
        Talk,
        "Tell me about different food I can make.",
        menu3,
    )
    .await;
    converse(
        &mut one,
        npc,
        Pick("Tell me about different food I can make."),
        "Tell me about different food",
        64,
    )
    .await;
    converse(&mut one, npc, Next, "Go back to teaching", 234).await;
    converse(
        &mut one,
        npc,
        Pick("Pie"),
        "Use a pot of flour with a bucket of water.",
        // Wrapped onto 244 (241 in the original).
        244,
    )
    .await;
    converse(
        &mut one,
        npc,
        Next,
        "Use the pastry dough with a pie dish",
        242,
    )
    .await;
    converse(&mut one, npc, Next, "cooking range. Mmmm...pie.", 242).await;
    converse(&mut one, npc, Next, "There's pizza too!", 244).await;
    converse(&mut one, npc, Next, "Fish and Meat", 234).await;
    converse(
        &mut one,
        npc,
        Pick("Go back to teaching"),
        "Can you teach me the basics of cooking please?",
        menu3,
    )
    .await;
    converse(&mut one, npc, Pick("Goodbye."), "Goodbye.", 64).await;
    conversation_ends(one).await;

    let (mut one, npc) = near_npc(
        address,
        saves,
        "crafttutor",
        [3211, 3213, 1],
        &[],
        |_| {},
        4900,
    )
    .await;
    converse(
        &mut one,
        npc,
        Talk,
        "Can you teach me the basics of crafting please?",
        64,
    )
    .await;
    converse(
        &mut one,
        npc,
        Next,
        // Four authored lines reflowed into four (the wrap).
        "associated with crafting will be marked on your mini",
        244,
    )
    .await;
    converse(&mut one, npc, Next, "I see... so where should I start?", 64).await;
    converse(
        &mut one,
        npc,
        Next,
        "you can find it on the roof of this very castle.",
        242,
    )
    .await;
    conversation_ends(one).await;

    let (mut one, npc) = near_npc(
        address,
        saves,
        "prayertutor",
        [3244, 3215, 0],
        &[],
        |_| {},
        4903,
    )
    .await;
    converse(&mut one, npc, Talk, "Tell me about different bones.", menu3).await;
    let tip = "I already know about the basic prayers, got any tips?";
    converse(&mut one, npc, Pick(tip), tip, 64).await;
    let from = one.texts.len();
    converse(&mut one, npc, Next, "? Always. There are many", 244).await;
    assert!(
        said_since(&one, from)
            .iter()
            .any(|t| t.starts_with("For you ") && t.to_lowercase().contains("prayertutor")),
        "the tip names the player: {:?}",
        said_since(&one, from)
    );
    converse(&mut one, npc, Next, "useful prayers.", 241).await;
    converse(&mut one, npc, Next, "wilderness is protect item.", 243).await;
    converse(
        &mut one,
        npc,
        Next,
        "a risky business, store your items",
        243,
    )
    .await;
    converse(&mut one, npc, Next, tip, menu3).await;
    converse(&mut one, npc, Pick("Goodbye."), "Goodbye.", 64).await;
    conversation_ends(one).await;
}

/// Wilfred, the woodcutting tutor (4906, docs/lumbridge-tutors.md), whose
/// only item-giving branch is the Skillcape of Woodcutting. Level 1: the
/// trees and axes menu, the axes branch (its item messages; "talk to me if
/// you have mislaid yours" gives no axe), back, goodbye; the inventory stays
/// empty. 99 Woodcutting with 99,000 coins: the offer, "Yes, please." and
/// the purchase: the coins removed, the cape 9807 (one mastered skill) and
/// the hood 9809 added, then the farewell. 99 Woodcutting with 98,999 coins:
/// the refusal "Sorry, I don't seem to have enough coins." with the coins
/// kept.
/// The quest framework (world/live/quests.rs) with Cook's Assistant's
/// ported Quest class. `questone`, a new character with a bucket of milk:
/// the login's quest tab varps (the points varp 101 and Cook's Assistant's
/// varp 29), the journal from the quest tab at stage 0, the start through
/// ContentAPI `startQuest` (the test probe `::questprobe`: no ported
/// dialogue calls it yet), the journal at stage 10 with the milk, a stage
/// advanced by `::setqueststage`, `::quest`'s debug page, the finish with
/// the reward screen, its rewards and the points, the reward screen's close
/// event, a second finish refused by the original's exception, the
/// requirement page of a quest without a registered class, then the save
/// and a returning login with the points and the completed journal.
async fn quests_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    use rs09_server::world::quests::{quest_name, quest_ordinal, table};
    const JOURNAL: i32 = 275;
    const REWARD: i32 = 277;
    const BLUE: &str = "<col=08088A>";
    const RED: &str = "<col=8A0808>";
    let players = saves.join("players");
    write_save(
        &players,
        "traceone",
        "questone",
        [3208, 3213, 0],
        &[(0, 1927, 1)],
    );
    let mut one = enter(address, "questone").await;
    let last_varp = |c: &Client, id: i32| {
        varps(c)
            .iter()
            .rev()
            .find(|(_, v, _)| *v == id)
            .map(|(_, _, value)| *value)
    };
    let text_at = |c: &Client, from: usize, interface: i32, child: i32| {
        c.texts[from..]
            .iter()
            .rev()
            .find(|(_, at, _)| *at == (interface << 16) | child)
            .map(|(_, _, t)| t.clone())
    };
    assert_eq!(last_varp(&one, 101), Some(0), "the points varp at login");
    assert_eq!(
        last_varp(&one, 29),
        Some(0),
        "Cook's Assistant's varp at login"
    );

    // The journal from the quest tab (QuestTabInterface, button 14).
    let from = one.texts.len();
    one.send(button(274, 14)).await;
    one.until(Duration::from_secs(5), "the journal at stage 0", |c| {
        c.opened.iter().any(|(_, id)| *id == JOURNAL) && text_at(c, from, JOURNAL, 13).is_some()
    })
    .await;
    assert_eq!(
        text_at(&one, from, JOURNAL, 2).as_deref(),
        Some("<col=8A0808>Cook's Assistant</col>")
    );
    assert_eq!(
        text_at(&one, from, JOURNAL, 12),
        Some(format!(
            "{BLUE}{BLUE}I can start this quest by speaking to the {RED}Cook{BLUE} in the"
        ))
    );

    // startQuest: hasRequirements, then start (stage 10 and the tab).
    let said = one.messages.len();
    one.send(command("questprobe start cooks_assistant")).await;
    one.until(Duration::from_secs(5), "the start", |c| {
        c.messages[said..]
            .iter()
            .any(|(_, m)| m.contains("[questprobe] start COOKS_ASSISTANT"))
    })
    .await;
    let outcome = one.messages[said..]
        .iter()
        .find(|(_, m)| m.contains("[questprobe]"))
        .unwrap()
        .1
        .clone();
    assert!(outcome.contains("Ok(\"true\")"), "{outcome}");
    assert_eq!(last_varp(&one, 29), Some(1), "started: the yellow name");

    // The journal at stage 10 with the milk in the inventory.
    let from = one.texts.len();
    one.send(button(274, 14)).await;
    one.until(Duration::from_secs(5), "the journal at stage 10", |c| {
        text_at(c, from, JOURNAL, 18).is_some()
    })
    .await;
    assert_eq!(
        text_at(&one, from, JOURNAL, 12),
        Some(format!(
            "{BLUE}{BLUE}It's the {RED}Duke of Lumbridge's{BLUE} birthday and I have to help"
        ))
    );
    assert_eq!(
        text_at(&one, from, JOURNAL, 15),
        Some(format!(
            "{BLUE}{BLUE}I have found a {RED}bucket of milk{BLUE} to give to the cook."
        ))
    );

    // ::setqueststage 15 20 (QuestCommandSet), then ::quest's debug page.
    let said = one.messages.len();
    one.send(command("setqueststage 15 20")).await;
    one.until(Duration::from_secs(5), "::setqueststage", |c| {
        c.messages[said..]
            .iter()
            .any(|(_, m)| m.contains("Setting Cook's Assistant to stage 20"))
    })
    .await;
    let from = one.texts.len();
    one.send(command("quest cook")).await;
    one.until(Duration::from_secs(5), "::quest", |c| {
        text_at(c, from, JOURNAL, 12).is_some()
    })
    .await;
    assert_eq!(
        text_at(&one, from, JOURNAL, 2).as_deref(),
        Some("<col=ecf0f1>questone's Quest Debug</col>")
    );
    let stage = text_at(&one, from, JOURNAL, 12).unwrap();
    assert!(
        stage.contains("<shad=2>15</shad>") && stage.contains("<shad=2>20</shad>"),
        "{stage}"
    );

    // finishQuest: the reward screen, the stage, the points, the rewards.
    let from = one.texts.len();
    let said = one.messages.len();
    one.send(command("questprobe finish cooks_assistant")).await;
    one.until(Duration::from_secs(5), "the reward screen", |c| {
        c.opened.iter().any(|(_, id)| *id == REWARD)
            && c.messages[said..]
                .iter()
                .any(|(_, m)| m.contains("[questprobe] finish"))
    })
    .await;
    for (child, text) in [
        (4, "You have completed the Cook's Assistant Quest!"),
        (7, "1"),
        (10, "1 Quest Point"),
        (11, "300 Cooking XP"),
    ] {
        assert_eq!(
            text_at(&one, from, REWARD, child).as_deref(),
            Some(text),
            "277:{child}"
        );
    }
    assert!(
        one.messages[said..]
            .iter()
            .any(|(_, m)| m == "Congratulations! Quest complete!")
    );
    assert_eq!(last_varp(&one, 101), Some(1), "one quest point");
    assert_eq!(last_varp(&one, 29), Some(2), "complete: the green name");
    // Skills.addExperience(COOKING, 300.0): the skill update (capped at 175
    // experience while the tutorial is not complete, as in the original).
    one.until(Duration::from_secs(5), "the cooking experience", |c| {
        c.skills.get(&7).is_some_and(|(_, xp)| *xp > 0)
    })
    .await;
    eprintln!("quests: cooking after the reward {:?}", one.skills.get(&7));

    // The reward screen's close event (questCloseEvent, then true).
    one.send(close_interface()).await;
    tokio::time::sleep(Duration::from_millis(1200)).await;
    // A second finish: the original's IllegalStateException.
    let said = one.messages.len();
    one.send(command("questprobe finish cooks_assistant")).await;
    one.until(Duration::from_secs(5), "the second finish", |c| {
        c.messages[said..]
            .iter()
            .any(|(_, m)| m.contains("[questprobe] finish"))
    })
    .await;
    let second = one.messages[said..]
        .iter()
        .find(|(_, m)| m.contains("[questprobe]"))
        .unwrap()
        .1
        .clone();
    assert!(
        second.contains("Tried to complete quest Cook's Assistant twice"),
        "{second}"
    );

    // The requirement page (QuestTabUtils) of the first quest-tab button
    // with requirements and no registered class.
    let registered: Vec<i32> = table::ORIGINAL.iter().map(|q| q.button).collect();
    let (button_id, name) = (13..=162)
        .find_map(|b| {
            let name = rs09_server::world::quests::tab_utils::name_for_button(b);
            let required = table::REQUIREMENTS.iter().any(|(_, q, reqs)| {
                quest_ordinal(q).map(quest_name) == Some(name) && !reqs.is_empty()
            });
            (required && !registered.contains(&b)).then_some((b, name))
        })
        .expect("a quest-tab button with requirements and no registered class");
    let from = one.texts.len();
    one.send(button(274, button_id)).await;
    one.until(Duration::from_secs(5), "the requirement page", |c| {
        text_at(c, from, JOURNAL, 310).is_some()
    })
    .await;
    assert_eq!(text_at(&one, from, JOURNAL, 2).as_deref(), Some(name));
    assert_eq!(
        text_at(&one, from, JOURNAL, 11).as_deref(),
        Some("<col=3366ff>[Quests Needed]</col> ")
    );
    eprintln!("quests: the requirement page of {name} (button {button_id})");

    // The save holds the stage and the points; a returning login reads them.
    let before = save_stamp(&players, "questone");
    one.writer.close(1000, "logout").await.unwrap();
    let save = logout_save(&players, "questone", before, "the quest state", None, |s| {
        s["quests"]["points"] == "1"
    })
    .await;
    let stages = save["quests"]["questStages"].as_array().unwrap();
    assert!(
        stages
            .iter()
            .any(|q| q["questId"] == "15" && q["questStage"] == "100"),
        "Cook's Assistant saved complete: {stages:?}"
    );
    assert_eq!(
        stages.len(),
        table::ORIGINAL.len(),
        "a stage for every registered quest"
    );
    tokio::time::sleep(Duration::from_secs(2)).await;
    let mut again = enter(address, "questone").await;
    assert_eq!(
        last_varp(&again, 101),
        Some(1),
        "the points after the login"
    );
    assert_eq!(last_varp(&again, 29), Some(2), "complete after the login");
    let from = again.texts.len();
    again.send(button(274, 14)).await;
    again
        .until(Duration::from_secs(5), "the completed journal", |c| {
            c.texts[from..]
                .iter()
                .any(|(_, _, t)| t.contains("QUEST COMPLETE!"))
        })
        .await;
    again.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

async fn woodsman_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    use Press::{Next, Pick, Talk};
    let at = [3231, 3244, 0];
    let master = |save: &mut Value| {
        save["skills"][8]["static"] = Value::String("99".into());
        save["skills"][8]["dynamic"] = Value::String("99".into());
        save["skills"][8]["experience"] = Value::String("13034431.0".into());
    };

    let (mut one, npc) = near_npc(address, saves, "woodsone", at, &[], |_| {}, 4906).await;
    let trees = "Tell me about different trees and axes.";
    converse(&mut one, npc, Talk, trees, 230).await;
    converse(&mut one, npc, Pick(trees), trees, 64).await;
    converse(&mut one, npc, Next, "Magic and other trees", 234).await;
    // sendItemMessage(1351, one string) is 241 with the whole text in 241:4
    // in the original, wider than the chatbox line; the line wrap (on by
    // default, docs/dialogue-line-wrap.md) sends it as three lines on 243.
    let from = one.texts.len();
    converse(
        &mut one,
        npc,
        Pick("Axes"),
        "his shop in Lumbridge, or talk to me if you have",
        243,
    )
    .await;
    assert_eq!(
        sent_lines(&one, from, 243, 4..7),
        [
            "Bronze axes are easy to get, simply go visit Bob in",
            "his shop in Lumbridge, or talk to me if you have",
            "mislaid yours.",
        ],
        "the Bronze axe line, wrapped"
    );
    assert!(
        !one.texts[from..].iter().any(|(_, p, _)| *p >> 16 == 241),
        "the one-line item message is not sent"
    );
    // Three authored lines, the third 55 units wide: reflowed into four.
    converse(
        &mut one,
        npc,
        Next,
        "can wield your woodcutting axe as a weapon",
        244,
    )
    .await;
    converse(&mut one, npc, Next, "anything up to steel you can buy", 244).await;
    converse(&mut one, npc, Next, "Rune axes can be player made", 244).await;
    converse(&mut one, npc, Next, "Oak and Willow", 234).await;
    converse(
        &mut one,
        npc,
        Pick("Go back to teaching"),
        "What is that cape you're wearing?",
        230,
    )
    .await;
    converse(&mut one, npc, Pick("Goodbye."), "Goodbye.", 64).await;
    assert_eq!(
        one.containers.get(&93).map_or(0, |c| c.len()),
        0,
        "no axe from the woodsman"
    );
    conversation_ends(one).await;

    let (mut one, npc) = near_npc(
        address,
        saves,
        "woodstwo",
        at,
        &[(0, 995, 99000)],
        master,
        4906,
    )
    .await;
    converse(
        &mut one,
        npc,
        Talk,
        "maybe you are interested in buying a Skillcape of",
        244,
    )
    .await;
    converse(&mut one, npc, Next, "No, thank you.", 228).await;
    converse(&mut one, npc, Pick("Yes, please."), "Yes, please.", 64).await;
    converse(
        &mut one,
        npc,
        Next,
        "Excellent! Wear that cape with pride my friend.",
        241,
    )
    .await;
    one.until_pinging(Duration::from_secs(10), "the cape and hood", |c| {
        c.slot_of(93, 9807).is_some()
            && c.slot_of(93, 9809).is_some()
            && c.slot_of(93, 995).is_none()
    })
    .await;
    converse(&mut one, npc, Next, "Will do, Wilfred.", 64).await;
    converse(&mut one, npc, Next, "Very well, farewell adventurer.", 241).await;
    conversation_ends(one).await;

    let (mut one, npc) = near_npc(
        address,
        saves,
        "woodsthree",
        at,
        &[(0, 995, 98999)],
        master,
        4906,
    )
    .await;
    converse(
        &mut one,
        npc,
        Talk,
        "maybe you are interested in buying a Skillcape of",
        244,
    )
    .await;
    converse(&mut one, npc, Next, "No, thank you.", 228).await;
    converse(&mut one, npc, Pick("Yes, please."), "Yes, please.", 64).await;
    converse(
        &mut one,
        npc,
        Next,
        "Sorry, I don't seem to have enough coins.",
        64,
    )
    .await;
    one.pump(Duration::from_secs(1)).await;
    let held = one.containers.get(&93).cloned().unwrap_or_default();
    assert_eq!(
        held.get(&0),
        Some(&(995, 98999)),
        "the coins are kept: {held:?}"
    );
    assert!(
        one.slot_of(93, 9807).is_none() && one.slot_of(93, 9809).is_none(),
        "no cape without the coins"
    );
    converse(&mut one, npc, Next, "Very well, farewell adventurer.", 241).await;
    conversation_ends(one).await;
}

/// Phileas, the Lumbridge Guide (2244, docs/lumbridge-tutors.md).
/// Characters made from traceone's save are administrators (`isStaff`):
/// the greeting, then four topics and "More Options..." (the bank hidden),
/// whose topics offer the P-Mod room; its answer, then the Continue that
/// ends the dialogue and reaches ModeratorZone.teleport, which the live
/// world refuses by name: the chatbox closes and the player stays put.
/// Regular players (accounts stored with rights 0; needs the in-process
/// world's account storage): the five topics with the bank and no "More
/// Options...", where to find a quest (no Cook's Assistant stage in the
/// save: the Cook) and the end; security, its two lines (the second
/// finishes a Lumbridge diary task) and back to the topics. A regular
/// standard ironman: the bank moves to "More Options...", whose topics offer
/// de-ironing; the three warnings, "Yes, I'm sure.", the check and "Sit
/// still for a moment..."; the next Continue reaches the spell's
/// Graphics.send at a location, refused by name, so the spell's line is
/// never sent and the dialogue is closed (the dead-end rule).
async fn lumbridge_guide_scenario(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
    accounts: Option<&Arc<dyn rs09_server::auth::storage::AccountStorage>>,
) {
    use Press::{Next, Pick, Talk};
    let at = [3233, 3229, 0];

    let (mut one, npc) = near_npc(address, saves, "guidestaff", at, &[], |_| {}, 2244).await;
    converse(&mut one, npc, Talk, "I am Phileas, the Lumbridge", 243).await;
    let from = one.texts.len();
    converse(&mut one, npc, Next, "More Options...", 234).await;
    assert!(
        !said_since(&one, from)
            .iter()
            .any(|t| t == "Where can I find a bank?"),
        "a staff member's bank topic is under More Options"
    );
    let pmod = "I would like to access the P-Mod room.";
    converse(&mut one, npc, Pick("More Options..."), pmod, 230).await;
    converse(&mut one, npc, Pick(pmod), pmod, 64).await;
    converse(&mut one, npc, Next, "Yes, of course.", 241).await;
    let before = one.position();
    let last = one.texts.last().map_or(0, |(_, p, _)| *p);
    let (frames, texts) = (one.frames.len(), one.texts.len());
    one.send(continue_option(last >> 16, 5)).await;
    one.pump(Duration::from_secs(3)).await;
    let after: Vec<i32> = one.frames[frames..]
        .iter()
        .map(|f| i32::from(f.opcode))
        .collect();
    assert!(after.contains(&149), "end() closes the chatbox: {after:?}");
    assert_eq!(one.texts.len(), texts, "nothing is said after the end");
    assert_eq!(one.position(), before, "the P-Mod room teleport is refused");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    let Some(accounts) = accounts else {
        eprintln!("SKIPPED: the Guide's regular players need their accounts in-process");
        return;
    };
    let regular = |name: &str| {
        let mut account = rs09_server::auth::account::UserAccountInfo::create_default(0);
        account.username = name.into();
        account.rights = 0;
        accounts.store(account.shared()).expect("a regular account");
    };

    regular("guideone");
    let (mut one, npc) = near_npc(address, saves, "guideone", at, &[], |_| {}, 2244).await;
    converse(&mut one, npc, Talk, "I am Phileas, the Lumbridge", 243).await;
    let from = one.texts.len();
    converse(&mut one, npc, Next, "Where can I find a bank?", 234).await;
    assert!(
        !said_since(&one, from)
            .iter()
            .any(|t| t == "More Options..."),
        "no More Options for a player who is neither staff nor an ironman"
    );
    let quest = "Where can I find a quest to go on?";
    converse(&mut one, npc, Pick(quest), quest, 64).await;
    converse(
        &mut one,
        npc,
        Next,
        "You can try talking to the Cook in the Lumbridge",
        242,
    )
    .await;
    conversation_ends(one).await;

    regular("guidetwo");
    let (mut one, npc) = near_npc(address, saves, "guidetwo", at, &[], |_| {}, 2244).await;
    converse(&mut one, npc, Talk, "I am Phileas, the Lumbridge", 243).await;
    converse(&mut one, npc, Next, "Where can I find a bank?", 234).await;
    let security = "I'd like to know more about security.";
    converse(&mut one, npc, Pick(security), security, 64).await;
    converse(&mut one, npc, Next, "Stronghold of Security", 244).await;
    converse(
        &mut one,
        npc,
        Next,
        "bit of an adventure at the same time.",
        244,
    )
    .await;
    converse(&mut one, npc, Next, "Where can I find a bank?", 234).await;
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    regular("guideiron");
    let ironman = |save: &mut Value| save["ironManMode"] = Value::String("1".into());
    let (mut one, npc) = near_npc(address, saves, "guideiron", at, &[], ironman, 2244).await;
    converse(&mut one, npc, Talk, "I am Phileas, the Lumbridge", 243).await;
    let from = one.texts.len();
    converse(&mut one, npc, Next, "More Options...", 234).await;
    assert!(
        !said_since(&one, from)
            .iter()
            .any(|t| t == "Where can I find a bank?"),
        "an ironman's bank topic is under More Options"
    );
    converse(
        &mut one,
        npc,
        Pick("More Options..."),
        "I would like to de-iron.",
        230,
    )
    .await;
    converse(
        &mut one,
        npc,
        Pick("I would like to de-iron."),
        "I would like to de-iron.",
        64,
    )
    .await;
    converse(&mut one, npc, Next, "let me give you a word of", 242).await;
    converse(
        &mut one,
        npc,
        Next,
        "you will not have the option to return.",
        242,
    )
    .await;
    converse(&mut one, npc, Next, "remove ironman mode?", 242).await;
    converse(&mut one, npc, Next, "No, I've changed my mind.", 228).await;
    converse(&mut one, npc, Pick("Yes, I'm sure."), "Yes, I'm sure.", 64).await;
    converse(&mut one, npc, Next, "let me just check one thing...", 241).await;
    converse(&mut one, npc, Next, "Sit", 242).await;
    let from = one.texts.len();
    let frames = one.frames.len();
    let last = one.texts.last().map_or(0, |(_, p, _)| *p);
    one.send(continue_option(last >> 16, 5)).await;
    one.pump(Duration::from_secs(3)).await;
    assert!(
        !said_since(&one, from)
            .iter()
            .any(|t| t.contains("strange spell")),
        "the spell is refused at Graphics.send: {:?}",
        said_since(&one, from)
    );
    // The dead-end rule (docs/content-porting.md): the refusal ends the
    // dialogue with DialogueInterpreter.close(), so the chatbox closes
    // (CloseInterface, 149) instead of staying on "Sit still".
    let after: Vec<i32> = one.frames[frames..]
        .iter()
        .map(|f| i32::from(f.opcode))
        .collect();
    assert!(
        after.contains(&149),
        "the refused de-iron closes the chatbox (149): frames {after:?}"
    );
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// A saved character made from another's save: its location and inventory
/// replaced (the native parser loads it at login like any returning one).
fn write_save(
    players: &std::path::Path,
    from: &str,
    name: &str,
    location: [i32; 3],
    inventory: &[(i32, i32, i32)],
) {
    write_save_with(players, from, name, location, inventory, |_| {});
}

/// [`write_save`] with a further edit of the save's JSON.
fn write_save_with(
    players: &std::path::Path,
    from: &str,
    name: &str,
    location: [i32; 3],
    inventory: &[(i32, i32, i32)],
    edit: impl FnOnce(&mut Value),
) {
    let text = std::fs::read_to_string(players.join(format!("{from}.json"))).unwrap();
    let mut save: Value = serde_json::from_str(&text).unwrap();
    save["core_data"]["location"] =
        Value::String(format!("{},{},{}", location[0], location[1], location[2]));
    save["core_data"]["inventory"] = Value::Array(
        inventory
            .iter()
            .map(|(slot, id, amount)| {
                serde_json::json!({"slot": slot.to_string(), "id": id.to_string(),
                    "amount": amount.to_string(), "charge": "1000"})
            })
            .collect(),
    );
    edit(&mut save);
    std::fs::write(
        players.join(format!("{name}.json")),
        serde_json::to_string(&save).unwrap(),
    )
    .unwrap();
}

/// Ground items, the item handlers and the equipment: a saved character in
/// Lumbridge castle's kitchen, on the start-up's ground spawn of a bowl
/// (1923 at 3208,3214), with a bronze dagger (1205) in its inventory; a
/// second character watches.
async fn items_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let spawn = [3208, 3214, 0];
    write_save(&players, "traceone", "groundone", spawn, &[(0, 1205, 1)]);
    write_save(&players, "traceone", "groundtwo", [3209, 3215, 0], &[]);
    let (code, one) = Client::login(address, "groundone").await;
    assert_eq!(code, 2, "groundone's login");
    let mut one = one.unwrap();
    one.until(Duration::from_secs(10), "groundone's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    assert_eq!(one.position(), spawn, "groundone's saved location");
    // The start-up's GroundSpawn is in the chunk synchronisation.
    one.until(Duration::from_secs(10), "the bowl spawn", |c| {
        c.ground_ids(spawn).contains(&1923)
    })
    .await;
    one.until(Duration::from_secs(10), "the inventory", |c| {
        c.slot_of(93, 1205) == Some(0)
    })
    .await;
    eprintln!("groundone sees the ground spawn 1923 at {spawn:?}; dagger 1205 in slot 0");

    // Take: the ground item packet, the legacy movement and arrival,
    // PickupPlugin and PickupHandler.take.
    let from = one.frames.len();
    one.send(take(1923, spawn[0], spawn[1])).await;
    one.until(Duration::from_secs(10), "the bowl in the inventory", |c| {
        c.slot_of(93, 1923).is_some() && !c.ground_ids(spawn).contains(&1923)
    })
    .await;
    let pickup_sound = updates::synth_sound(2582, 1, 0);
    assert!(
        one.frames[from..].contains(&pickup_sound),
        "the pickup sound (2582)"
    );
    let slot = one.slot_of(93, 1923).unwrap();
    eprintln!("groundone took 1923 into slot {slot}; the spawn left the ground");

    // A second character next to it.
    let (code, two) = Client::login(address, "groundtwo").await;
    assert_eq!(code, 2, "groundtwo's login");
    let mut two = two.unwrap();
    two.until(Duration::from_secs(10), "groundtwo's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    assert!(
        !two.ground_ids(spawn).contains(&1923),
        "the taken spawn is gone for a new viewer"
    );

    // Drop: processItemAction, InteractPlugin.handleItemOption and its
    // pulse, DropListener through InteractionListeners, the soft script.
    let from = one.frames.len();
    one.send(item_option5(1923, slot)).await;
    one.until(Duration::from_secs(10), "the dropped bowl", |c| {
        c.slot_of(93, 1923).is_none() && c.ground_ids(spawn).contains(&1923)
    })
    .await;
    let drop_sound = updates::synth_sound(2739, 1, 0);
    assert!(
        one.frames[from..].contains(&drop_sound),
        "the drop sound (2739)"
    );
    // A dropped item is private to its dropper for its first 100 ticks.
    two.pump(Duration::from_millis(1500)).await;
    assert!(
        !two.ground_ids(spawn).contains(&1923),
        "the dropped bowl is private to groundone"
    );
    eprintln!("groundone dropped 1923 at {spawn:?} (private: groundtwo does not see it)");

    // Take it again (a dropped item, the dropper's own), after the
    // `droppedItem:1923` deadline (two ticks after the drop).
    one.pump(Duration::from_millis(1500)).await;
    let from = one.messages.len();
    one.send(take(1923, spawn[0], spawn[1])).await;
    one.pump(Duration::from_millis(3000)).await;
    assert!(
        one.slot_of(93, 1923).is_some(),
        "the dropped bowl was not taken back; messages since: {:?}",
        &one.messages[from..]
    );
    one.until(Duration::from_secs(10), "the bowl taken back", |c| {
        c.slot_of(93, 1923).is_some() && !c.ground_ids(spawn).contains(&1923)
    })
    .await;
    eprintln!("groundone took the dropped bowl back: drop/pickup round trip over TCP");

    // Slot switch (opcode 231): the bowl moves to inventory slot 5
    // (processSlotSwitch, switchItem over the canonical inventory).
    let bowl = one.slot_of(93, 1923).unwrap();
    one.send(slot_switch(bowl, 5)).await;
    one.until(Duration::from_secs(10), "the bowl in slot 5", |c| {
        c.slot_of(93, 1923) == Some(5) && c.slot_of(93, 1205) == Some(0)
    })
    .await;
    eprintln!("groundone switched the bowl from slot {bowl} to slot 5");
    // Use-with (opcode 27): the dagger on the bowl; no listener, plugin or
    // UseWithHandler takes it, so runUnhandledAction answers.
    let from = one.messages.len();
    one.send(use_item_on_item(1205, 0, 1923, 5)).await;
    one.until(
        Duration::from_secs(10),
        "the unhandled use-with message",
        |c| {
            c.messages[from..]
                .iter()
                .any(|(_, m)| m == "Nothing interesting happens.")
        },
    )
    .await;
    eprintln!("groundone used 1205 on 1923: \"Nothing interesting happens.\"");

    // Wield: EquipHandler over the canonical EquipmentContainer.
    one.send(item_option2(1205, 0)).await;
    one.until(
        Duration::from_secs(10),
        "the dagger in the weapon slot",
        |c| {
            c.containers.get(&94).and_then(|e| e.get(&3)) == Some(&(1205, 1))
                && c.slot_of(93, 1205).is_none()
        },
    )
    .await;
    eprintln!("groundone wields 1205: equipment slot 3, inventory slot 0 empty");
    // The second player sees the weapon in groundone's appearance block.
    let index_one = one.index as usize;
    two.until(
        Duration::from_secs(10),
        "groundone's appearance with the dagger",
        |c| {
            c.updates.iter().flat_map(|(_, u)| &u.extended).any(|e| {
                e.index == index_one
                    && e.fields.iter().any(|f| match f {
                        // The weapon slot (3) carries a worn item: 0x8000 plus
                        // the item's equipment index.
                        players::Field::Appearance { appearance, .. } => {
                            appearance.slots[3] >= 0x8000
                        }
                        _ => false,
                    })
            })
        },
    )
    .await;
    eprintln!("groundtwo sees groundone's appearance with the dagger (1205)");

    // Examine: an item and an NPC.
    let from = one.messages.len();
    one.send(item_examine(1205)).await;
    one.until(Duration::from_secs(10), "the item examine", |c| {
        c.messages.len() > from
    })
    .await;
    eprintln!("item examine of 1205: {:?}", one.messages[from].1);
    let near = one.npcs.actors.iter().map(|(i, n)| (*i, n.type_id)).next();
    if let Some((index, id)) = near {
        let from = one.messages.len();
        one.send(npc_examine(id)).await;
        one.until(Duration::from_secs(10), "the NPC examine", |c| {
            c.messages.len() > from
        })
        .await;
        eprintln!(
            "NPC examine of {id} (index {index}): {:?}",
            one.messages[from].1
        );
    }
    two.writer.close(1000, "logout").await.unwrap();
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The region zones (ZoneBuilder.startup): a saved character in the
/// wilderness north of Edgeville's ditch enters WildernessZone at login:
/// overlay 381 and its level line through SkullManager.setLevel.
async fn wilderness_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let at = [3093, 3525, 0];
    write_save(&players, "traceone", "wildone", at, &[]);
    let (code, one) = Client::login(address, "wildone").await;
    assert_eq!(code, 2, "wildone's login");
    let mut one = one.unwrap();
    let pointer = (381 << 16) | 1;
    one.until(
        Duration::from_secs(10),
        "the wilderness overlay and level",
        |c| {
            let opened = c.frames.iter().any(|f| {
                matches!(
                    updates::ServerUpdate::decode(f),
                    Ok(Some(updates::ServerUpdate::OpenInterface {
                        interface: 381,
                        ..
                    }))
                )
            });
            let level = c.frames.iter().any(|f| {
                matches!(updates::ServerUpdate::decode(f),
                Ok(Some(updates::ServerUpdate::InterfaceText { pointer: p, ref text, .. }))
                    if p == pointer && text.as_slice() == b"Level: 1")
            });
            opened && level
        },
    )
    .await;
    assert_eq!(one.position(), at, "wildone's saved location");
    eprintln!("wildone entered WildernessZone at {at:?}: overlay 381, \"Level: 1\"");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// Shops: `shopone` stands in Lumbridge's general store with 100 coins and
/// a bronze dagger. Trade (NPC option 3) on the shop keeper (520, a ShopNPC of
/// the start-up) goes through the native InteractionListeners (Shops'
/// "trade" listener and destination override, the walk and the arrival) and
/// `Shop.openFor`: the stock interface (620) with its side tab (621).
/// Buy-1 (196 on 620:23, slot 0) takes the price and gives a pot (1931);
/// Value (155 on 621:0) answers with the dagger's price; Sell-1 (196) puts
/// the dagger in the store's player stock and pays for it; Buy-X (234) asks
/// for an amount (script 108/109) and the answer (INPUT_INT 23) buys two more
/// pots through `RunScript.processInput` and `shop::run_amount`; Close
/// (184) runs the shop's onClose(620).
async fn shop_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_save(
        &players,
        "traceone",
        "shopone",
        [3214, 3241, 0],
        &[(0, 995, 100), (1, 1205, 1)],
    );
    let (code, one) = Client::login(address, "shopone").await;
    assert_eq!(code, 2, "shopone's login");
    let mut one = one.unwrap();
    one.until(Duration::from_secs(10), "shopone's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    let keeper = |c: &Client| {
        c.npcs
            .actors
            .iter()
            .find(|(_, n)| n.type_id == 520)
            .map(|(i, _)| *i as i32)
    };
    one.until(Duration::from_secs(15), "the shop keeper", |c| {
        keeper(c).is_some()
    })
    .await;
    let coins = |c: &Client| {
        c.containers
            .get(&93)
            .and_then(|i| i.values().find(|(id, _)| *id == 995).map(|(_, n)| *n))
            .unwrap_or(0)
    };
    let pots = |c: &Client| {
        c.containers
            .get(&93)
            .map(|i| i.values().filter(|(id, _)| *id == 1931).count())
            .unwrap_or(0)
    };
    // The shop keeper wanders: a walk that ends without reaching it trades
    // with it again (npc_action_until).
    let opened = one.opened.len();
    npc_action_until(&mut one, "the shop interface", keeper, npc_option3, |c| {
        c.opened[opened..].iter().any(|(_, id)| *id == 620)
            && c.opened[opened..].iter().any(|(_, id)| *id == 621)
    })
    .await;
    assert!(
        one.texts
            .iter()
            .any(|(_, _, t)| t == "Lumbridge General Store"),
        "the shop's title"
    );
    // Buy one pot.
    let before = coins(&one);
    one.send(if_button(196, 620, 23, 0)).await;
    one.until(Duration::from_secs(10), "a bought pot", |c| {
        pots(c) == 1 && coins(c) < before
    })
    .await;
    let paid = before - coins(&one);
    // The dagger's value, then its sale.
    let from = one.messages.len();
    one.send(if_button(155, 621, 0, 1)).await;
    one.until(Duration::from_secs(10), "the dagger's value", |c| {
        c.messages[from..]
            .iter()
            .any(|(_, m)| m.contains("This shop will buy this item for"))
    })
    .await;
    let before = coins(&one);
    one.send(if_button(196, 621, 0, 1)).await;
    one.until(Duration::from_secs(10), "the dagger sold", |c| {
        c.slot_of(93, 1205).is_none() && coins(c) > before
    })
    .await;
    let earned = coins(&one) - before;
    // The sale switched the shown tab to the store's player stock: back to
    // the main stock (620:25), then Buy-X: the amount prompt and two more pots.
    one.send(if_button(155, 620, 25, -1)).await;
    one.pump(Duration::from_millis(700)).await;
    let from = one.frames.len();
    one.send(if_button(234, 620, 23, 0)).await;
    one.until(Duration::from_secs(10), "the amount prompt", |c| {
        c.frames[from..].iter().any(|f| {
            matches!(
                updates::ServerUpdate::decode(f),
                Ok(Some(updates::ServerUpdate::RunClientScript {
                    id: 108 | 109,
                    ..
                }))
            )
        })
    })
    .await;
    one.send(frame(23, &[&2i32.to_be_bytes()])).await;
    one.until(Duration::from_secs(10), "two more pots", |c| pots(c) == 3)
        .await;
    one.send(close_interface()).await;
    one.pump(Duration::from_secs(1)).await;
    eprintln!(
        "shopone: bought a pot for {paid} coins, sold the dagger for {earned}, bought two more through Buy-X"
    );
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
    // The same "trade" listener inside a content zone, and a ground item.
    zone_npc_part(address, &players).await;
}

/// ZoneMonitor.interact before an NPC or ground item option
/// (super::content_zones), next to the shop scenario's Lumbridge trade
/// (outside any zone, unaffected) and the items scenario's drop and take.
///
/// - Port Phasmatys' ghost shopkeeper (1699) is inside PhasmatysZone, whose
///   interact takes any NPC named like a ghost while the player has no
///   amulet of ghostspeak (552) equipped (it opens the NPC's dialogue,
///   which this world does not run): "Trade" is refused at the arrival of
///   Shops' listener, so no shop opens. With the amulet equipped the zone
///   answers false and the shop opens.
/// - A duel area (DuelArea, 3332..=3357, 3244..=3258) takes every option
///   of a player without a duel session: an inventory Drop
///   (`handleItemOption` asks the zones before the ITEM listeners), Follow
///   (the legacy path's walk and arrival) and Trade with (the listener
///   path's arrival) do nothing and say nothing.
/// - The Varrock guard zone counts a pickpocket of a guard (a named skip)
///   and lets ThievingListeners answer.
async fn zone_npc_part(address: std::net::SocketAddr, players: &std::path::Path) {
    let keeper_at = [3659, 3480];
    let shopkeeper = |c: &Client| {
        c.npcs
            .actors
            .iter()
            .find(|(_, n)| n.type_id == 1699)
            .map(|(i, _)| *i as i32)
    };
    for (name, amulet) in [("ghostnot", false), ("ghostyes", true)] {
        write_save_with(
            players,
            "traceone",
            name,
            [keeper_at[0] + 1, keeper_at[1], 0],
            &[],
            |save| {
                if amulet {
                    save["core_data"]["equipment"] = serde_json::json!([
                        {"slot": "2", "id": "552", "amount": "1", "charge": "1000"}
                    ]);
                }
            },
        );
        let (code, client) = Client::login(address, name).await;
        assert_eq!(code, 2, "{name}'s login");
        let mut client = client.unwrap();
        client
            .until(Duration::from_secs(10), "the rebuild", |c| {
                c.base.is_some() && !c.updates.is_empty()
            })
            .await;
        client
            .until(Duration::from_secs(15), "the ghost shopkeeper", |c| {
                shopkeeper(c).is_some()
            })
            .await;
        let index = shopkeeper(&client).unwrap();
        let (opened, messages) = (client.opened.len(), client.messages.len());
        client.send(npc_option3(index)).await;
        if amulet {
            client
                .until_pinging(Duration::from_secs(20), "the ghost's shop", |c| {
                    c.opened[opened..].iter().any(|(_, id)| *id == 620)
                })
                .await;
            assert!(
                client
                    .texts
                    .iter()
                    .any(|(_, _, t)| t == "Port Phasmatys General Store"),
                "the ghost shop's title"
            );
            client.send(close_interface()).await;
            eprintln!("{name} (amulet of ghostspeak) traded with the ghost shopkeeper");
        } else {
            client.pump(Duration::from_secs(8)).await;
            // The walk to the shopkeeper runs (the zone is asked at the
            // arrival, as in the original); then nothing: no shop, no
            // dialogue or other interface, no message.
            assert_eq!(
                client.opened[opened..],
                [],
                "an interface opened for the refused ghost Trade (PhasmatysZone not asked)"
            );
            assert_eq!(
                game_messages(&client, messages),
                Vec::<String>::new(),
                "the refused ghost Trade answered"
            );
            eprintln!("{name} (no amulet): PhasmatysZone took the ghost's Trade, no shop");
        }
        client.writer.close(1000, "logout").await.unwrap();
        tokio::time::sleep(Duration::from_secs(2)).await;
    }

    // A duel area (no duel session): the inventory drop
    // (`handleItemOption`'s zone check), a player's Follow (the legacy
    // path, FollowOptionPlugin's walk and arrival) and Trade with (the
    // listener path, RequestOption's walk and arrival) are all taken.
    let one_at = [3345, 3250, 0];
    let two_at = [3347, 3250, 0];
    write_save(players, "traceone", "duelone", one_at, &[(0, 1923, 1)]);
    write_save(players, "traceone", "dueltwo", two_at, &[]);
    let mut one = enter(address, "duelone").await;
    let mut two = enter(address, "dueltwo").await;
    let index_two = two.index;
    one.until(Duration::from_secs(10), "dueltwo in view", |c| {
        c.players.players[index_two as usize].is_some()
    })
    .await;
    // Drop: refused before DropListener, the bowl stays in the inventory.
    let (messages, opened) = (one.messages.len(), one.opened.len());
    one.send(item_option5(1923, 0)).await;
    one.pump(Duration::from_secs(3)).await;
    assert_eq!(
        one.slot_of(93, 1923),
        Some(0),
        "the bowl was dropped in the arena"
    );
    assert!(
        !one.ground_ids(one_at).contains(&1923),
        "the bowl is on the arena floor"
    );
    assert_eq!(
        game_messages(&one, messages),
        Vec::<String>::new(),
        "the refused drop answered"
    );
    assert_eq!(
        one.opened[opened..],
        [],
        "the refused drop opened an interface"
    );
    // Follow (a walking handler): duelone walks to where dueltwo stood,
    // the arrival is refused, and it does not follow dueltwo away.
    let messages = one.messages.len();
    one.send(player_follow(index_two)).await;
    let target = [3351, 3250, 0];
    two.send(actions::worldspace_walk(target[0], target[1], false))
        .await;
    two.until_pinging(Duration::from_secs(15), "dueltwo's walk", |c| {
        c.position() == target
    })
    .await;
    one.pump(Duration::from_secs(3)).await;
    let here = one.position();
    assert!(
        (here[0] - target[0]).abs() > 1 || (here[1] - target[1]).abs() > 1,
        "duelone followed dueltwo inside the arena: at {here:?}"
    );
    assert_eq!(
        game_messages(&one, messages),
        Vec::<String>::new(),
        "the refused follow answered"
    );
    // Trade with: duelone walks up to dueltwo, then the arrival is refused:
    // no offer message for either and no trade request for dueltwo.
    let (messages_one, messages_two) = (one.messages.len(), two.messages.len());
    let (opened_one, opened_two) = (one.opened.len(), two.opened.len());
    one.send(player_trade(index_two)).await;
    for _ in 0..6 {
        one.pump(Duration::from_secs(1)).await;
        two.pump(Duration::from_millis(50)).await;
    }
    assert_eq!(
        game_messages(&one, messages_one),
        Vec::<String>::new(),
        "the refused trade answered duelone"
    );
    assert_eq!(
        game_messages(&two, messages_two),
        Vec::<String>::new(),
        "dueltwo got a trade request"
    );
    assert_eq!(
        one.opened[opened_one..],
        [],
        "a trade screen opened for duelone"
    );
    assert_eq!(
        two.opened[opened_two..],
        [],
        "a trade screen opened for dueltwo"
    );
    eprintln!(
        "duelone in a duel arena: DuelArea took Drop, Follow and Trade with (bowl kept, duelone at {:?})",
        one.position()
    );
    one.writer.close(1000, "logout").await.unwrap();
    two.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // The Varrock guard zone (3198..=3225, 3445..=3471): a pickpocket of a
    // guard (5920) counts it (a named skip) and answers false, so
    // ThievingListeners runs: level 1 is below the guard's 40.
    let start = [3214, 3459, 0];
    write_save(players, "traceone", "guardthief", start, &[]);
    let mut thief = enter(address, "guardthief").await;
    let guard = |c: &Client| {
        let base = c.base?;
        c.npcs
            .actors
            .iter()
            .filter(|(_, n)| n.type_id == 5920)
            .min_by_key(|(_, n)| {
                let (dx, dy) = (
                    base[0] + n.tile[0] - start[0],
                    base[1] + n.tile[1] - start[1],
                );
                dx.abs().max(dy.abs())
            })
            .map(|(i, _)| *i as i32)
    };
    thief
        .until_pinging(Duration::from_secs(15), "a guard in view", |c| {
            guard(c).is_some()
        })
        .await;
    const LEVEL: &str = "You need a Thieving level of 40 to do that.";
    let mut answered = false;
    for _ in 0..4 {
        let from = thief.messages.len();
        thief.send(npc_option3(guard(&thief).unwrap())).await;
        for _ in 0..12 {
            thief.pump(Duration::from_secs(1)).await;
            if thief.messages[from..].iter().any(|(_, m)| m == LEVEL) {
                answered = true;
                break;
            }
        }
        if answered {
            break;
        }
    }
    assert!(
        answered,
        "the guard's pickpocket never answered (the zone refused it?)"
    );
    eprintln!("guardthief pickpocketed a Varrock guard inside the guard zone: \"{LEVEL}\"");
    thief.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}
/// The chat messages since `from` without the development-mode debug lines
/// (`player.debug`: the packet handlers' interaction dumps and
/// InteractPlugin's request lines), which the original also sends before
/// any zone is asked.
fn game_messages(c: &Client, from: usize) -> Vec<String> {
    const DEBUG: [&str; 9] = [
        "[ITEM INTERACT]",
        "[NPC INTERACT]",
        "ID: ",
        "Option: ",
        "SpawnLoc: ",
        "WrapperID: ",
        "-----",
        "Received interaction request",
        "Option handler being used",
    ];
    c.messages[from..]
        .iter()
        .map(|(_, m)| m.clone())
        .filter(|m| !DEBUG.iter().any(|d| m.starts_with(d)))
        .collect()
}
/// PLAYER_ACTION: Follow (71, option index 2) and Trade with (180, index 3).
fn player_follow(index: i32) -> Frame {
    frame(71, &[&la16(index)])
}
fn player_trade(index: i32) -> Frame {
    frame(180, &[&la16(index)])
}

/// Logs a saved character in and waits for its rebuild.
/// COMMAND (44): the line after "::", zero-terminated.
fn command(line: &str) -> Frame {
    let mut payload = line.as_bytes().to_vec();
    payload.push(0);
    Frame {
        opcode: 44,
        payload,
    }
}

/// `::` commands through the installed command system. `cmdone` is an
/// administrator (the development configuration's `noauth_default_admin`):
/// `::to lumbridge` sends it through its TeleportManager to the row's
/// location, `::tele x y z` sets its teleport location, `::item 995 100`
/// spawns coins into the inventory (SpawnCommandSet), `::setlevel attack 50`
/// sets the attack level (DevelopmentCommandSet's body, ported in the live
/// world), an unknown name answers "command not found" and a body without a
/// port (`::max`) changes nothing. `cmdtwo` has the rights of a regular
/// player: the configuration's `dev = true` (GameSettings.isDevMode) lets
/// it run commands too, as `Command.attemptHandling` does; the refusal of a
/// regular player outside dev mode is `live_world_commands_refuse_*`.
/// `::getattribute` follows GameAttributes' "/save:" and default rules, and
/// `::ban` and `::jail` (withheld in the live world) change nothing.
async fn commands_scenario(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
    accounts: Option<&Arc<dyn rs09_server::auth::storage::AccountStorage>>,
) {
    let players = saves.join("players");
    write_save(&players, "traceone", "cmdone", [3213, 3424, 0], &[]);
    let mut one = enter(address, "cmdone").await;
    assert_eq!(one.position(), [3213, 3424, 0], "cmdone's saved location");
    one.send(command("to lumbridge")).await;
    one.until(Duration::from_secs(10), "::to lumbridge", |c| {
        c.position() == [3222, 3217, 0]
    })
    .await;
    one.send(command("tele 3221 3219 0")).await;
    one.until(Duration::from_secs(5), "::tele 3221 3219 0", |c| {
        c.position() == [3221, 3219, 0]
    })
    .await;
    one.send(command("item 995 100")).await;
    one.until(Duration::from_secs(5), "::item 995 100", |c| {
        c.containers
            .get(&93)
            .is_some_and(|c| c.values().any(|&(id, n)| id == 995 && n == 100))
    })
    .await;
    one.send(command("setlevel attack 50")).await;
    one.until(Duration::from_secs(5), "::setlevel attack 50", |c| {
        c.skills.get(&0).is_some_and(|s| s.0 == 50)
    })
    .await;
    let from = one.messages.len();
    one.send(command("nosuchcommand")).await;
    one.until(Duration::from_secs(5), "command not found", |c| {
        c.messages[from..]
            .iter()
            .any(|(_, m)| m.contains("nosuchcommand: command not found"))
    })
    .await;
    // A body without a port is refused: nothing changes, the world goes on
    // (`::max` is DevelopmentCommandSet's, `::noclip` VisualCommand's).
    one.send(command("noclip")).await;
    one.send(command("max")).await;
    one.pump(Duration::from_secs(2)).await;
    assert_eq!(one.skills.get(&0).map(|s| s.0), Some(50), "::max refused");
    one.send(command("item 1205 1")).await;
    one.until(
        Duration::from_secs(5),
        "the world after a refused body",
        |c| {
            c.containers
                .get(&93)
                .is_some_and(|c| c.values().any(|&(id, _)| id == 1205))
        },
    )
    .await;
    // `::getattribute` answers with GameAttributes.getAttribute(key, fail):
    // "/save:" is removed from the key, and an absent key prints the
    // empty default.
    one.send(command("setattribute /save:cmdtest 5")).await;
    let from = one.messages.len();
    one.send(command("getattribute /save:cmdtest")).await;
    one.send(command("getattribute cmdtest")).await;
    one.send(command("getattribute cmdabsent")).await;
    one.until(Duration::from_secs(5), "three ::getattribute lines", |c| {
        c.messages[from..]
            .iter()
            .filter(|(_, m)| m.contains("Attribute: "))
            .count()
            == 3
    })
    .await;
    let lines: Vec<&str> = one.messages[from..]
        .iter()
        .map(|(_, m)| m.as_str())
        .filter(|m| m.contains("Attribute: "))
        .collect();
    assert!(
        lines[0].contains("Attribute: /save:cmdtest Value: 5"),
        "{lines:?}"
    );
    assert!(
        lines[1].contains("Attribute: cmdtest Value: 5"),
        "{lines:?}"
    );
    assert!(
        lines[2].contains("Attribute: cmdabsent Value: </col>"),
        "{lines:?}"
    );
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    let Some(accounts) = accounts else {
        eprintln!("SKIPPED: the regular player's commands need its account in-process");
        return;
    };
    write_save(&players, "traceone", "cmdtwo", [3222, 3218, 0], &[]);
    {
        let mut account = rs09_server::auth::account::UserAccountInfo::create_default(0);
        account.username = "cmdtwo".into();
        account.rights = 0;
        accounts.store(account.shared()).expect("cmdtwo's account");
    }
    let mut two = enter(address, "cmdtwo").await;
    // ::ban and ::jail are withheld before their bodies: no account write,
    // no message, and the player stays online (the ::item below still runs).
    let from = two.messages.len();
    two.send(command("ban cmdtwo 1d")).await;
    two.send(command("jail 10 cmdtwo")).await;
    two.pump(Duration::from_secs(2)).await;
    let ban_end = accounts
        .get_account_info("cmdtwo", 0)
        .expect("cmdtwo's account")
        .lock()
        .unwrap()
        .ban_end_time;
    assert_eq!(ban_end, 0, "::ban wrote nothing");
    assert!(
        !two.messages[from..]
            .iter()
            .any(|(_, m)| m.contains("Banned user") || m.contains("jail")),
        "refused moderation bodies sent nothing: {:?}",
        &two.messages[from..]
    );
    two.send(command("item 995 7")).await;
    two.until(
        Duration::from_secs(5),
        "a regular player's ::item in dev mode",
        |c| {
            c.containers
                .get(&93)
                .is_some_and(|c| c.values().any(|&(id, n)| id == 995 && n == 7))
        },
    )
    .await;
    two.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

async fn enter(address: std::net::SocketAddr, name: &str) -> Client {
    let (code, client) = Client::login(address, name).await;
    assert_eq!(code, 2, "{name}'s login");
    let mut client = client.unwrap();
    client
        .until(Duration::from_secs(10), "the rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
    client
}

/// Requests and a trade between two players: `tradeone` (a bronze dagger)
/// uses Trade with on `tradetwo` (the global handlers' RequestOption
/// listener through the native InteractionListeners, the walk to the player,
/// `RequestManager.request`): "Sending a trade offer..." and the other's
/// ":tradereq:" line. `tradetwo` answers with Trade with: the request is
/// accepted and both get the trade screen (335 with the side tab 336).
/// `tradeone` offers the dagger (155 on 336:0, slot 0), both accept
/// (335:16), the second screen (334) opens, both accept (334:20):
/// `TradeContainer` gives the dagger to `tradetwo`.
async fn trade_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_save(
        &players,
        "traceone",
        "tradeone",
        [3210, 3222, 0],
        &[(0, 1205, 1)],
    );
    write_save(&players, "traceone", "tradetwo", [3211, 3222, 0], &[]);
    let mut one = enter(address, "tradeone").await;
    let mut two = enter(address, "tradetwo").await;
    let (index_one, index_two) = (one.index, two.index);
    one.until(Duration::from_secs(10), "tradetwo in view", |c| {
        c.players.players[index_two as usize].is_some()
    })
    .await;
    two.until(Duration::from_secs(10), "tradeone in view", |c| {
        c.players.players[index_one as usize].is_some()
    })
    .await;
    let (from_one, from_two) = (one.messages.len(), two.messages.len());
    one.send(player_trade(index_two)).await;
    one.until(Duration::from_secs(15), "the trade offer's message", |c| {
        c.messages[from_one..]
            .iter()
            .any(|(_, m)| m.contains("Sending a trade offer..."))
    })
    .await;
    two.until(Duration::from_secs(15), "the trade request", |c| {
        c.messages[from_two..]
            .iter()
            .any(|(_, m)| m.contains("tradeone:tradereq:"))
    })
    .await;
    let (opened_one, opened_two) = (one.opened.len(), two.opened.len());
    two.send(player_trade(index_one)).await;
    two.until(Duration::from_secs(15), "tradetwo's trade screen", |c| {
        c.opened[opened_two..].iter().any(|(_, id)| *id == 335)
    })
    .await;
    one.until(Duration::from_secs(15), "tradeone's trade screen", |c| {
        c.opened[opened_one..].iter().any(|(_, id)| *id == 335)
            && c.opened[opened_one..].iter().any(|(_, id)| *id == 336)
    })
    .await;
    // The offer, then both accept the first screen.
    one.send(if_button(155, 336, 0, 0)).await;
    one.until(Duration::from_secs(10), "the dagger offered", |c| {
        c.slot_of(93, 1205).is_none()
    })
    .await;
    let (opened_one, opened_two) = (one.opened.len(), two.opened.len());
    one.send(if_button(155, 335, 16, -1)).await;
    one.pump(Duration::from_millis(900)).await;
    two.send(if_button(155, 335, 16, -1)).await;
    one.until(Duration::from_secs(10), "tradeone's second screen", |c| {
        c.opened[opened_one..].iter().any(|(_, id)| *id == 334)
    })
    .await;
    two.until(Duration::from_secs(10), "tradetwo's second screen", |c| {
        c.opened[opened_two..].iter().any(|(_, id)| *id == 334)
    })
    .await;
    one.send(if_button(155, 334, 20, -1)).await;
    one.pump(Duration::from_millis(900)).await;
    two.send(if_button(155, 334, 20, -1)).await;
    two.until(Duration::from_secs(10), "the dagger traded", |c| {
        c.slot_of(93, 1205).is_some()
    })
    .await;
    one.pump(Duration::from_secs(1)).await;
    assert!(
        one.slot_of(93, 1205).is_none(),
        "tradeone gave the dagger away"
    );
    eprintln!("tradeone and tradetwo: request, acceptance, both screens, the dagger changed hands");
    one.writer.close(1000, "logout").await.unwrap();
    two.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// Following: `followone` uses Follow on `followtwo` (the player option's
/// InteractPlugin with the bound FollowOptionPlugin: the walk to the
/// player, then its `MovementPulse(player, target, FOLLOW_ENTITY)`), and
/// when `followtwo` walks six tiles west `followone` ends on a tile
/// next to it.
async fn follow_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_save(&players, "traceone", "followone", [3222, 3222, 0], &[]);
    write_save(&players, "traceone", "followtwo", [3219, 3222, 0], &[]);
    let mut one = enter(address, "followone").await;
    let mut two = enter(address, "followtwo").await;
    let index_two = two.index;
    one.until(Duration::from_secs(10), "followtwo in view", |c| {
        c.players.players[index_two as usize].is_some()
    })
    .await;
    one.send(player_follow(index_two)).await;
    one.until(Duration::from_secs(15), "followone beside followtwo", |c| {
        let here = c.position();
        (here[0] - 3219).abs() <= 1 && (here[1] - 3222).abs() <= 1
    })
    .await;
    let target = [3213, 3222, 0];
    two.send(actions::worldspace_walk(target[0], target[1], false))
        .await;
    two.until(Duration::from_secs(15), "followtwo's walk", |c| {
        c.position() == target
    })
    .await;
    let end = Instant::now() + Duration::from_secs(20);
    let mut ping = Instant::now();
    loop {
        let here = one.position();
        if (here[0] - target[0]).abs() <= 1 && (here[1] - target[1]).abs() <= 1 {
            break;
        }
        assert!(
            Instant::now() < end,
            "followone did not follow: at {here:?}"
        );
        if ping.elapsed() > Duration::from_secs(5) {
            one.send(frame(93, &[])).await;
            two.send(frame(93, &[])).await;
            ping = Instant::now();
        }
        one.pump(Duration::from_millis(200)).await;
        two.pump(Duration::from_millis(50)).await;
    }
    eprintln!(
        "followone followed followtwo to {:?} (followtwo at {target:?})",
        one.position()
    );
    one.writer.close(1000, "logout").await.unwrap();
    two.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}
/// ITEM_ACTION_4 (161): an inventory item's fourth option (Empty).
fn item_option4(id: i32, slot: i32) -> Frame {
    frame(161, &[&li32(149 << 16), &la16(id), &la16(slot)])
}
/// ITEM_ACTION_1 (156): an inventory item's first option (Eat, Drink).
fn item_option1(id: i32, slot: i32) -> Frame {
    frame(156, &[&la16(slot), &sa16(id), &li32(149 << 16)])
}

/// Eating and drinking: `eatone` (4 of its 10 hitpoints, shrimps 315, a
/// strength potion (4) 113) eats the shrimps (ITEM option "eat" through the
/// native InteractionListeners to ConsumableListener and `Food.consume`):
/// "You eat the shrimps.", the shrimps leave the inventory, hitpoints go
/// from 4 to 7 with "It heals some health.", animation 829 and sound 2393.
/// The self steps (speed > 0) of each player update since update `from`
/// that moved the client's own player: 2 for a run tick, 1 for a walk tick.
fn self_steps(c: &Client, from: usize) -> Vec<usize> {
    c.updates[from..]
        .iter()
        .map(|(_, u)| {
            u.movements
                .iter()
                .filter(|m| {
                    matches!(m, players::Movement::Step { index, speed, .. }
                        if *index == players::SELF && *speed > 0)
                })
                .count()
        })
        .filter(|n| *n > 0)
        .collect()
}

/// Run energy packets (234) since frame `from`, in order.
fn energies(c: &Client, from: usize) -> Vec<i32> {
    c.frames[from..]
        .iter()
        .filter_map(|f| match updates::ServerUpdate::decode(f) {
            Ok(Some(updates::ServerUpdate::RunEnergy { energy })) => Some(energy),
            _ => None,
        })
        .collect()
}

/// The settings toggles (`SettingsTabInterface` on 261 and the run orb's
/// `on(TOPSTAT_RUN_750)` through the native Settings): the settings tab's
/// Run button (261:3) turns run on (`toggleRun`, varp 173 = 1); a walk then
/// moves two tiles a tick (WalkingQueue reads `isRunToggled()`) and the
/// energy drops; the run orb (750:1) turns it off (varp 173 = 0) and the
/// walk back moves one tile a tick while the energy restores. Then the
/// chat effects (261:4, varp 171), split private chat (261:5, varp 287),
/// mouse buttons (261:6, varp 170) and accept aid (261:7, varp 427)
/// buttons each set their varp to 1.
async fn run_toggle_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let start = [3222, 3218, 0];
    write_save_with(&players, "traceone", "runone", start, &[], |save| {
        save["settings"]["runToggled"] = Value::Bool(false);
        save["settings"]["runEnergy"] = Value::String("100.0".into());
    });
    let mut one = enter(address, "runone").await;
    let target = [start[0] + 12, start[1], 0];
    let varp_since = |c: &Client, from: usize, id: i32, value: i32| {
        varps(c)
            .iter()
            .any(|(n, i, v)| *n >= from && *i == id && *v == value)
    };

    // Run on from the settings tab.
    let from = one.frames.len();
    one.send(button(261, 3)).await;
    one.until(Duration::from_secs(10), "run on (varp 173 = 1)", |c| {
        varp_since(c, from, 173, 1)
    })
    .await;
    let (frames_from, updates_from) = (one.frames.len(), one.updates.len());
    one.send(actions::worldspace_walk(target[0], target[1], false))
        .await;
    let path = track_walk(&mut one, Duration::from_secs(20), target).await;
    let run = self_steps(&one, updates_from);
    let drained = energies(&one, frames_from);
    eprintln!("runone ran {path:?}: steps per tick {run:?}, energy {drained:?}");
    assert_eq!(one.position(), target, "runone reached {target:?}");
    assert!(
        run.len() >= 3 && run[..run.len() - 1].iter().all(|n| *n == 2),
        "running moves two tiles a tick: {run:?}"
    );
    assert!(
        drained.last().is_some_and(|e| *e < 100),
        "the energy drained while running: {drained:?}"
    );
    let low = *drained.last().unwrap();

    // Run off from the run orb.
    let from = one.frames.len();
    one.send(button(750, 1)).await;
    one.until(Duration::from_secs(10), "run off (varp 173 = 0)", |c| {
        varp_since(c, from, 173, 0)
    })
    .await;
    let (frames_from, updates_from) = (one.frames.len(), one.updates.len());
    one.send(actions::worldspace_walk(start[0], start[1], false))
        .await;
    let path = track_walk(&mut one, Duration::from_secs(20), start).await;
    let walk = self_steps(&one, updates_from);
    let restored = energies(&one, frames_from);
    eprintln!("runone walked {path:?}: steps per tick {walk:?}, energy {restored:?}");
    assert_eq!(one.position(), start, "runone walked back to {start:?}");
    assert!(
        walk.len() >= 6 && walk.iter().all(|n| *n == 1),
        "walking moves one tile a tick: {walk:?}"
    );
    assert!(
        restored.last().is_some_and(|e| *e > low),
        "the energy restored while walking: {low} then {restored:?}"
    );

    // The other four settings toggles.
    for (child, varp) in [(4, 171), (5, 287), (6, 170), (7, 427)] {
        let from = one.frames.len();
        one.send(button(261, child)).await;
        one.until(
            Duration::from_secs(10),
            &format!("261:{child} sets varp {varp} to 1"),
            |c| varp_since(c, from, varp, 1),
        )
        .await;
        eprintln!("runone: 261:{child} set varp {varp} to 1");
    }
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// Drinking the potion (`Potion.consume`) leaves a three-dose potion (115),
/// raises Strength above 1 and, two ticks later, the SOFT dose script says
/// "You have 3 doses of potion left.".
async fn eat_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_save_with(
        &players,
        "traceone",
        "eatone",
        [3220, 3225, 0],
        &[(0, 315, 1), (1, 113, 1)],
        |save| {
            save["skills"][3]["lifepoints"] = Value::String("4".into());
        },
    );
    let mut one = enter(address, "eatone").await;
    one.until(Duration::from_secs(10), "eatone's hitpoints", |c| {
        c.skills.get(&3).map(|s| s.0) == Some(4)
    })
    .await;
    let (from, updates_from) = (one.messages.len(), one.updates.len());
    one.send(item_option1(315, 0)).await;
    one.until(Duration::from_secs(10), "the shrimps eaten", |c| {
        c.slot_of(93, 315).is_none() && c.skills.get(&3).map(|s| s.0) == Some(7)
    })
    .await;
    let said =
        |c: &Client, from: usize, what: &str| c.messages[from..].iter().any(|(_, m)| m == what);
    assert!(
        said(&one, from, "You eat the shrimps."),
        "the eating message"
    );
    assert!(
        said(&one, from, "It heals some health."),
        "the healing message"
    );
    one.until(Duration::from_secs(5), "the eating animation", |c| {
        c.updates[updates_from..].iter().any(|(_, u)| {
            u.extended.iter().any(|e| {
                e.fields
                    .iter()
                    .any(|f| matches!(f, players::Field::Animation { id: 829, .. }))
            })
        })
    })
    .await;
    // The potion, after the eat clock (NEXT_CONSUME is not set by plain food).
    let from = one.messages.len();
    one.send(item_option1(113, 1)).await;
    one.until(Duration::from_secs(10), "the potion drunk", |c| {
        c.slot_of(93, 115) == Some(1) && c.skills.get(&2).is_some_and(|s| s.0 > 1)
    })
    .await;
    one.until(Duration::from_secs(10), "the dose message", |c| {
        said(c, from, "You have 3 doses of potion left.")
    })
    .await;
    assert!(
        said(&one, from, "You drink some of your strength potion."),
        "the drinking message"
    );
    eprintln!(
        "eatone: ate the shrimps (hitpoints 4 -> 7), drank a dose (Strength {} of 1, three doses left)",
        one.skills[&2].0
    );
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// Summoning creation, then the training room ([`training_room_part`]).
/// Creation at the obelisk 28731 at [2716, 3211, 0]
/// (ObeliskOptionPlugin, SummoningCreationPlugin, ObeliskHandler and
/// CreatePulse), played as a player would:
/// - "Renew-points" (option 2) at Summoning 5 of 10 restores the points; a
///   second time answers that they are full.
/// - "Infuse-pouch" (option 1) opens 669; "Infuse-5" (opcode 196) of the
///   spirit wolf pouch (slot 0) with the items of two makes two pouches,
///   4.8 experience each, after the obelisk's four-tick wait.
/// - A pouch used on the obelisk opens 673; "Transform" (155) of the howl
///   scroll (slot 0) turns one pouch into ten scrolls.
/// - The made pouch summons a spirit wolf, one point of ten; the thorny
///   snail's pouch needs level 13 to summon; the obelisk renews the point.
/// - "Infuse-X" (234) of the dreadfowl pouch (slot 1, level 4) asks for the
///   amount and, at level 10 with no gold charm left, refuses.
/// - "Infuse" of the thorny snail pouch (slot 3, level 13) refuses the
///   level.
async fn summoning_scenario(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
    logged: Option<&std::sync::Mutex<Vec<String>>>,
) {
    summoning_creation_part(address, saves).await;
    training_room_part(address, saves, logged).await;
}

/// SummoningTrainingRoom (summoning::training_room, live/items/summoning.rs)
/// in Pikkupstix's house in Taverley, played by a character on Wolf Whistle
/// with the trapdoor key:
/// - at stage 10 "Open" on the trapdoor (4039 at 2927, 3444, whose varp 1178
///   child is 28675) answers "The trapdoor is locked."; "Climb-up" on the
///   stairs (28572) starts FluffyCutscene, which the live world refuses by
///   name (the activity framework is not installed): the player stays put;
/// - at stage 40 (`::setqueststage`) "Open" takes the key and sets varp 1178
///   to 4101 (open, saved), "Climb-down" (28676) climbs to the obelisk
///   cellar at 2209, 5348, the cellar ladder (28714) climbs back to 2926,
///   3444, and "Close" sets 1178 to 2053.
async fn training_room_part(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
    logged: Option<&std::sync::Mutex<Vec<String>>>,
) {
    const TRAPDOOR: (i32, i32, i32) = (4039, 2927, 3444);
    const STAIRS: (i32, i32, i32) = (28572, 2925, 3442);
    const LADDER: (i32, i32, i32) = (28714, 2209, 5349);
    let players = saves.join("players");
    write_save_with(
        &players,
        "traceone",
        "trainee",
        [2926, 3444, 0],
        &[(0, 12528, 1)],
        |save| {
            save["quests"]["questStages"]
                .as_array_mut()
                .expect("the save's quest stages")
                .push(serde_json::json!({"questId": "146", "questStage": "10"}));
        },
    );
    let mut one = enter(address, "trainee").await;
    let said =
        |c: &Client, from: usize, line: &str| c.messages[from..].iter().any(|(_, m)| m == line);
    let last_varp = |c: &Client, id: i32| {
        varps(c)
            .iter()
            .rev()
            .find(|(_, v, _)| *v == id)
            .map(|(_, _, value)| *value)
    };
    let key = |c: &Client| {
        c.containers
            .get(&93)
            .is_some_and(|slots| slots.values().any(|(id, _)| *id == 12528))
    };

    // Stage 10: locked; the stairs start the cutscene, refused by name.
    let from = one.messages.len();
    one.send(scenery_option(1, TRAPDOOR.0, TRAPDOOR.1, TRAPDOOR.2))
        .await;
    one.until_pinging(Duration::from_secs(20), "the trapdoor locked", |c| {
        said(c, from, "The trapdoor is locked.")
    })
    .await;
    assert!(key(&one), "the key stays before stage 40");
    let before = logged.map_or(0, |l| l.lock().unwrap().len());
    one.send(scenery_option(1, STAIRS.0, STAIRS.1, STAIRS.2))
        .await;
    if let Some(logged) = logged {
        one.until_pinging(Duration::from_secs(20), "the cutscene refused", |_| {
            logged.lock().unwrap()[before..]
                .iter()
                .any(|l| l.contains("ActivityManager.start(") && l.contains("fluffy cutscene"))
        })
        .await;
    } else {
        one.pump(Duration::from_secs(4)).await;
    }
    assert_eq!(
        one.position()[2],
        0,
        "the refused climb leaves the player downstairs"
    );
    eprintln!("trainee: the trapdoor is locked at stage 10 and the stairs' cutscene is refused");

    // Stage 40: the key opens it; down to the obelisk and back; closed.
    let said_to = one.messages.len();
    one.send(command("setqueststage 146 40")).await;
    one.until_pinging(Duration::from_secs(5), "::setqueststage", |c| {
        c.messages[said_to..]
            .iter()
            .any(|(_, m)| m.contains("to stage 40"))
    })
    .await;
    one.send(scenery_option(1, TRAPDOOR.0, TRAPDOOR.1, TRAPDOOR.2))
        .await;
    one.until_pinging(Duration::from_secs(20), "the trapdoor opened", |c| {
        last_varp(c, 1178) == Some(4101) && !key(c)
    })
    .await;
    one.pump(Duration::from_secs(1)).await;
    one.send(scenery_option(1, TRAPDOOR.0, TRAPDOOR.1, TRAPDOOR.2))
        .await;
    one.until_pinging(Duration::from_secs(20), "down to the obelisk", |c| {
        c.position() == [2209, 5348, 0]
    })
    .await;
    one.pump(Duration::from_secs(1)).await;
    one.send(scenery_option(1, LADDER.0, LADDER.1, LADDER.2))
        .await;
    one.until_pinging(Duration::from_secs(20), "back up the ladder", |c| {
        c.position() == [2926, 3444, 0]
    })
    .await;
    one.pump(Duration::from_secs(1)).await;
    one.send(scenery_option(2, TRAPDOOR.0, TRAPDOOR.1, TRAPDOOR.2))
        .await;
    one.until_pinging(Duration::from_secs(20), "the trapdoor closed", |c| {
        last_varp(c, 1178) == Some(2053)
    })
    .await;
    eprintln!(
        "trainee: opened the trapdoor with the key, climbed to the obelisk and back, closed it"
    );
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// Pouch and scroll creation (see [`summoning_scenario`]'s list above).
async fn summoning_creation_part(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let obelisk = (28731, 2716, 3211);
    let inventory = [
        (0, 12158, 2),
        (1, 12183, 20),
        (2, 12155, 1),
        (3, 12155, 1),
        (4, 2859, 1),
        (5, 2859, 1),
        (6, 12019, 1),
    ];
    write_save_with(
        &players,
        "traceone",
        "summoner",
        [2719, 3211, 0],
        &inventory,
        |save| {
            // Wolf Whistle done: SummonFamiliarPlugin's gate.
            save["quests"]["questStages"]
                .as_array_mut()
                .expect("the save's quest stages")
                .push(serde_json::json!({"questId": "146", "questStage": "100"}));
            save["skills"][23]["static"] = Value::String("10".into());
            save["skills"][23]["dynamic"] = Value::String("5".into());
            // The experience stays under the 175 an unfinished tutorial caps it at.
            save["skills"][23]["experience"] = Value::String("0.0".into());
        },
    );
    let mut one = enter(address, "summoner").await;
    let said =
        |c: &Client, from: usize, line: &str| c.messages[from..].iter().any(|(_, m)| m == line);
    let amount = |c: &Client, id: i32| -> i32 {
        c.containers
            .get(&93)
            .map(|slots| {
                slots
                    .values()
                    .filter(|(item, _)| *item == id)
                    .map(|(_, amount)| *amount)
                    .sum()
            })
            .unwrap_or(0)
    };

    // Renew-points: 5 of 10, then full.
    let from = one.messages.len();
    one.send(scenery_option(2, obelisk.0, obelisk.1, obelisk.2))
        .await;
    one.until_pinging(Duration::from_secs(20), "the points renewed", |c| {
        said(c, from, "You renew your summoning points.")
    })
    .await;
    one.until_pinging(Duration::from_secs(5), "Summoning back at 10", |c| {
        c.skills.get(&23).map(|s| s.0) == Some(10)
    })
    .await;
    one.pump(Duration::from_secs(2)).await;
    one.send(scenery_option(2, obelisk.0, obelisk.1, obelisk.2))
        .await;
    one.until_pinging(Duration::from_secs(20), "the points already full", |c| {
        said(c, from, "You already have full summoning points.")
    })
    .await;
    eprintln!(
        "summoner renewed the summoning points at {:?}",
        one.position()
    );

    // Infuse-pouch, then Infuse-5 of the spirit wolf pouch: two are made.
    let opened = one.opened.len();
    one.send(scenery_option(1, obelisk.0, obelisk.1, obelisk.2))
        .await;
    one.until_pinging(Duration::from_secs(20), "the pouch interface", |c| {
        c.opened[opened..].iter().any(|(_, id)| *id == 669)
    })
    .await;
    one.send(if_button(196, 669, 15, 0)).await;
    one.until_pinging(Duration::from_secs(20), "two spirit wolf pouches", |c| {
        amount(c, 12047) == 2
    })
    .await;
    one.pump(Duration::from_secs(2)).await;
    assert_eq!(
        (
            amount(&one, 12158),
            amount(&one, 12183),
            amount(&one, 12155),
            amount(&one, 2859)
        ),
        (0, 6, 0, 0),
        "the charms, 14 shards, the pouches and the bones are used"
    );
    assert_eq!(
        one.skills.get(&23).map(|s| s.1),
        Some(9),
        "two pouches are 9.6 experience"
    );

    // A pouch used on the obelisk opens 673; Transform makes ten scrolls.
    let opened = one.opened.len();
    let slot = (0..28)
        .find(|&s| {
            one.containers
                .get(&93)
                .and_then(|slots| slots.get(&s))
                .is_some_and(|(id, _)| *id == 12047)
        })
        .expect("a spirit wolf pouch");
    one.send(use_with_scenery(
        12047, slot, obelisk.0, obelisk.1, obelisk.2,
    ))
    .await;
    one.until_pinging(Duration::from_secs(20), "the scroll interface", |c| {
        c.opened[opened..].iter().any(|(_, id)| *id == 673)
    })
    .await;
    one.send(if_button(155, 673, 15, 0)).await;
    one.until_pinging(Duration::from_secs(20), "ten howl scrolls", |c| {
        amount(c, 12425) == 10
    })
    .await;
    one.pump(Duration::from_secs(2)).await;
    assert_eq!(amount(&one, 12047), 1, "one pouch is transformed");

    // The made pouch summons a spirit wolf (FamiliarManager.summon): one
    // point of the ten; the thorny snail's pouch needs level 13; the
    // obelisk renews the point.
    let from = one.messages.len();
    let slot = (0..28)
        .find(|&s| {
            one.containers
                .get(&93)
                .and_then(|slots| slots.get(&s))
                .is_some_and(|(id, _)| *id == 12019)
        })
        .expect("the thorny snail pouch");
    one.send(item_option4(12019, slot)).await;
    one.until_pinging(
        Duration::from_secs(20),
        "the thorny snail's summon level",
        |c| {
            said(
                c,
                from,
                "You need a Summoning level of 13 to summon this familiar.",
            )
        },
    )
    .await;
    let slot = (0..28)
        .find(|&s| {
            one.containers
                .get(&93)
                .and_then(|slots| slots.get(&s))
                .is_some_and(|(id, _)| *id == 12047)
        })
        .expect("the spirit wolf pouch");
    one.send(item_option4(12047, slot)).await;
    one.until_pinging(Duration::from_secs(20), "the spirit wolf summoned", |c| {
        amount(c, 12047) == 0 && !nearest_npcs(c, &[6829]).is_empty()
    })
    .await;
    one.until_pinging(Duration::from_secs(5), "one summoning point spent", |c| {
        c.skills.get(&23).map(|s| s.0) == Some(9)
    })
    .await;
    one.send(scenery_option(2, obelisk.0, obelisk.1, obelisk.2))
        .await;
    one.until_pinging(Duration::from_secs(20), "the point renewed", |c| {
        c.skills.get(&23).map(|s| s.0) == Some(10)
    })
    .await;
    eprintln!("summoner summoned the made spirit wolf and renewed its point");

    // Infuse-X of the dreadfowl pouch: the prompt, then the refusal.
    let from = one.messages.len();
    let opened = one.opened.len();
    one.send(scenery_option(1, obelisk.0, obelisk.1, obelisk.2))
        .await;
    one.until_pinging(Duration::from_secs(20), "the pouch interface again", |c| {
        c.opened[opened..].iter().any(|(_, id)| *id == 669)
    })
    .await;
    one.send(if_button(234, 669, 15, 1)).await;
    one.pump(Duration::from_secs(2)).await;
    one.send(frame(23, &[&3i32.to_be_bytes()])).await;
    one.until_pinging(Duration::from_secs(20), "the missing items", |c| {
        said(c, from, "You don't have the required item(s) to make this.")
    })
    .await;
    // Thorny snail at level 10: the level.
    let opened = one.opened.len();
    one.send(scenery_option(1, obelisk.0, obelisk.1, obelisk.2))
        .await;
    one.until_pinging(
        Duration::from_secs(20),
        "the pouch interface a third time",
        |c| c.opened[opened..].iter().any(|(_, id)| *id == 669),
    )
    .await;
    one.send(if_button(155, 669, 15, 3)).await;
    one.until_pinging(Duration::from_secs(20), "the thorny snail's level", |c| {
        said(
            c,
            from,
            "You need a Summoning level of at least 13 in order to do this.",
        )
    })
    .await;
    eprintln!("summoner infused two spirit wolf pouches and transformed one into ten howl scrolls");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// Combat familiars' special moves (world::summoning::specials, the familiar
/// combat rules joined): a saved character in the Lumbridge chicken pen with
/// Wolf Whistle complete, Summoning 54, a spirit wolf pouch with five howl
/// scrolls, a thorny snail pouch with five slime spray scrolls, an abyssal
/// parasite pouch with five abyssal drain scrolls and a spirit saratrice
/// pouch with five petrifying gaze scrolls.
/// - The wolf's Howl (a howl scroll used on a chicken, packet 239 from 662):
///   the scroll goes (5 to 4) and the chicken runs off (it moves away from
///   where it stood). (The scroll's experience is not checked: the base
///   save has not finished the tutorial, so Skills caps it.)
/// - Howl from the tab's special button (the owner is the special's node)
///   is refused ("You can only target monsters with this special move.").
/// - The snail's Slime Spray on a chicken out of combat: "Your familiar
///   cannot fight whilst you are not in combat." and no scroll is used.
/// - The player attacks a chicken, then Slime Spray on it: the scroll goes
///   (5 to 4) and the snail's hit pulse runs on the world pulser.
/// - Summoning 54: the abyssal parasite's Abyssal Drain and the spirit
///   saratrice's Petrifying Gaze (both drain prayer points) on a chicken in
///   combat: the scroll goes (5 to 4) and the world keeps running (an NPC's
///   prayer drain is skipped by name, not sent to the player skills).
async fn familiar_combat_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let at = [3232, 3294, 0];
    write_save_with(
        &players,
        "traceone",
        "famfight",
        at,
        &[
            (0, 12047, 1),
            (1, 12425, 5),
            (2, 12019, 1),
            (3, 12459, 5),
            (4, 12035, 1),
            (5, 12454, 5),
            (6, 12099, 1),
            (7, 12458, 5),
        ],
        |save| {
            save["quests"]["questStages"]
                .as_array_mut()
                .expect("the save's quest stages")
                .push(serde_json::json!({"questId": "146", "questStage": "100"}));
            // Summoning 54: the abyssal parasite's level.
            save["skills"][23]["static"] = Value::String("54".into());
            save["skills"][23]["dynamic"] = Value::String("54".into());
            save["skills"][23]["experience"] = Value::String("150872.0".into());
        },
    );
    let mut one = enter(address, "famfight").await;
    let held = |c: &Client, id: i32| -> i32 {
        c.containers
            .get(&93)
            .map(|slots| {
                slots
                    .values()
                    .filter(|(item, _)| *item == id)
                    .map(|(_, amount)| *amount)
                    .sum()
            })
            .unwrap_or(0)
    };
    let said =
        |c: &Client, from: usize, what: &str| c.messages[from..].iter().any(|(_, m)| m == what);
    let chickens = |c: &Client| -> Vec<(usize, [i32; 3])> {
        let base = c.base.unwrap();
        let here = c.position();
        let mut found: Vec<(usize, [i32; 3])> = c
            .npcs
            .actors
            .iter()
            .filter(|(_, n)| n.type_id == 41 || n.type_id == 1017)
            .map(|(i, n)| (*i, [base[0] + n.tile[0], base[1] + n.tile[1], base[2]]))
            .collect();
        found.sort_by_key(|(_, t)| (t[0] - here[0]).abs() + (t[1] - here[1]).abs());
        found
    };

    // Summon the spirit wolf.
    let slot = one.slot_of(93, 12047).expect("the wolf pouch");
    one.send(item_option4(12047, slot)).await;
    one.until_pinging(Duration::from_secs(15), "the spirit wolf summoned", |c| {
        c.slot_of(93, 12047).is_none() && !nearest_npcs(c, &[6829]).is_empty()
    })
    .await;
    one.pump(Duration::from_secs(2)).await;

    // Howl on a chicken: the scroll is used and the chicken runs.
    let mut howled = None;
    for (index, tile) in chickens(&one).into_iter().take(4) {
        one.send(spell_on_npc(662, 65, index)).await;
        let end = Instant::now() + Duration::from_secs(6);
        let mut ping = Instant::now();
        while Instant::now() < end && held(&one, 12425) == 5 {
            one.pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
        }
        if held(&one, 12425) == 4 {
            howled = Some((index, tile));
            break;
        }
    }
    let (index, tile) = howled.expect("Howl used a howl scroll on a chicken (5 to 4)");
    one.until_pinging(Duration::from_secs(10), "the howled chicken runs", |c| {
        let base = c.base.unwrap();
        c.npcs
            .actors
            .get(&index)
            .is_some_and(|n| [base[0] + n.tile[0], base[1] + n.tile[1], base[2]] != tile)
    })
    .await;
    eprintln!("famfight: Howl on chicken {index} at {tile:?}: scroll used, the chicken ran");

    // Howl on a player (the owner): refused by the class.
    let from = one.messages.len();
    one.pump(Duration::from_secs(4)).await;
    // The tab's special button: the special's node is the owner.
    one.send(if_button(155, 662, 65, -1)).await;
    one.until_pinging(Duration::from_secs(10), "Howl on a player refused", |c| {
        said(
            c,
            from,
            "You can only target monsters with this special move.",
        )
    })
    .await;
    assert_eq!(held(&one, 12425), 4, "no howl scroll used on a player");

    // Dismiss the wolf; summon the thorny snail.
    one.send(if_button(196, 662, 53, -1)).await;
    one.until_pinging(Duration::from_secs(10), "the spirit wolf dismissed", |c| {
        nearest_npcs(c, &[6829]).is_empty()
    })
    .await;
    let slot = one.slot_of(93, 12019).expect("the snail pouch");
    one.send(item_option4(12019, slot)).await;
    one.until_pinging(Duration::from_secs(15), "the thorny snail summoned", |c| {
        c.slot_of(93, 12019).is_none() && !nearest_npcs(c, &[6806]).is_empty()
    })
    .await;
    one.pump(Duration::from_secs(2)).await;

    // Slime Spray out of combat: refused, no scroll used.
    let (index, _) = chickens(&one)[0];
    let from = one.messages.len();
    one.send(spell_on_npc(662, 65, index)).await;
    one.until_pinging(Duration::from_secs(10), "Slime Spray out of combat", |c| {
        said(
            c,
            from,
            "Your familiar cannot fight whilst you are not in combat.",
        )
    })
    .await;
    assert_eq!(
        held(&one, 12459),
        5,
        "no slime spray scroll used out of combat"
    );

    // Attack a chicken, then Slime Spray on it.
    let mut sprayed = false;
    for (index, tile) in chickens(&one).into_iter().take(4) {
        eprintln!("famfight attacks chicken {index} at {tile:?}");
        one.send(frame(3, &[&la16(index as i32)])).await;
        one.pump(Duration::from_millis(1800)).await;
        one.send(spell_on_npc(662, 65, index)).await;
        let end = Instant::now() + Duration::from_secs(6);
        let mut ping = Instant::now();
        while Instant::now() < end && held(&one, 12459) == 5 {
            one.pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
        }
        if held(&one, 12459) == 4 {
            sprayed = true;
            break;
        }
        one.send(frame(93, &[])).await;
    }
    assert!(
        sprayed,
        "Slime Spray used a scroll on a chicken in combat (5 to 4)"
    );
    one.pump(Duration::from_secs(3)).await;
    eprintln!("famfight: Slime Spray used in combat");
    one.send(if_button(196, 662, 53, -1)).await;
    one.until_pinging(Duration::from_secs(10), "the thorny snail dismissed", |c| {
        nearest_npcs(c, &[6806]).is_empty()
    })
    .await;
    one.pump(Duration::from_secs(1)).await;

    // The prayer drains on an NPC (Skills.decrementPrayerPoints of an NPC,
    // skipped by name): the abyssal parasite's Abyssal Drain and the spirit
    // saratrice's Petrifying Gaze, each on a chicken in combat; the scroll
    // goes and the world goes on (the player keeps pinging).
    for (pouch, npc, scroll, what) in [
        (12035, 6818, 12454, "Abyssal Drain"),
        (12099, 6879, 12458, "Petrifying Gaze"),
    ] {
        let slot = one.slot_of(93, pouch).expect("the pouch");
        one.send(item_option4(pouch, slot)).await;
        one.until_pinging(Duration::from_secs(15), what, |c| {
            c.slot_of(93, pouch).is_none() && !nearest_npcs(c, &[npc]).is_empty()
        })
        .await;
        one.pump(Duration::from_secs(2)).await;
        let mut drained = false;
        for (index, tile) in chickens(&one).into_iter().take(4) {
            eprintln!("famfight attacks chicken {index} at {tile:?} for {what}");
            one.send(frame(3, &[&la16(index as i32)])).await;
            one.pump(Duration::from_millis(1800)).await;
            one.send(spell_on_npc(662, 65, index)).await;
            let end = Instant::now() + Duration::from_secs(6);
            let mut ping = Instant::now();
            while Instant::now() < end && held(&one, scroll) == 5 {
                one.pump_pinging(&mut ping, Duration::from_millis(200))
                    .await;
            }
            if held(&one, scroll) == 4 {
                drained = true;
                break;
            }
            one.send(frame(93, &[])).await;
        }
        assert!(
            drained,
            "{what} used a scroll on a chicken in combat (5 to 4)"
        );
        // The world is still running after the drain (it panicked here
        // when an NPC's prayer drain went to the player-only skills).
        one.pump(Duration::from_secs(3)).await;
        one.send(if_button(196, 662, 53, -1)).await;
        one.until_pinging(Duration::from_secs(10), "the familiar dismissed", |c| {
            nearest_npcs(c, &[npc]).is_empty()
        })
        .await;
        one.send(frame(93, &[])).await;
        one.pump(Duration::from_secs(2)).await;
        eprintln!("famfight: {what} on a chicken in combat");
    }
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The skilling familiars (world::summoning::specials) at Draynor's net
/// fishing spot, Summoning 99 and Wolf Whistle done, every special from the
/// summoning tab's special button (the owner is the special's node):
/// - Albino rat (12067): Cheese Feast uses a scroll (5 to 4), the rat
///   produces four cheese ("Your familiar has produced items.") and the
///   tab's withdraw-all hands them over.
/// - Granite crab (12009): Stony Shell uses a scroll and raises Defence by
///   4 (1 to 5); then net fishing with the crab out: it steps ahead of the
///   player (FishingListener's forager walk) and its passive action runs at
///   each roll until shrimps are caught.
/// - Magpie (12041): Thieving Fingers uses a scroll, and its
///   visualizeSpecialMove override raises Thieving by 2 (1 to 3).
/// - Ibis (12531): Fish Rain uses a scroll and, three ticks later, raw fish
///   lie on the ground around the player.
async fn familiar_skill_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let at = [3088, 3228, 0];
    write_save_with(
        &players,
        "traceone",
        "famskill",
        at,
        &[
            (0, 12067, 1),
            (1, 12430, 5),
            (2, 12009, 1),
            (3, 12533, 5),
            (4, 12041, 1),
            (5, 12426, 5),
            (6, 12531, 1),
            (7, 12424, 5),
            (8, 303, 1),
        ],
        |save| {
            save["quests"]["questStages"]
                .as_array_mut()
                .expect("the save's quest stages")
                .push(serde_json::json!({"questId": "146", "questStage": "100"}));
            save["skills"][23]["static"] = Value::String("99".into());
            save["skills"][23]["dynamic"] = Value::String("99".into());
        },
    );
    let mut one = enter(address, "famskill").await;
    let held = |c: &Client, id: i32| -> i32 {
        c.containers
            .get(&93)
            .map(|slots| {
                slots
                    .values()
                    .filter(|(item, _)| *item == id)
                    .map(|(_, amount)| *amount)
                    .sum()
            })
            .unwrap_or(0)
    };
    let said =
        |c: &Client, from: usize, what: &str| c.messages[from..].iter().any(|(_, m)| m == what);
    let level = |c: &Client, skill: i32| c.skills.get(&skill).map_or(-1, |s| s.0);
    async fn summon(one: &mut Client, pouch: i32, npc: i32, what: &str) {
        let slot = one.slot_of(93, pouch).expect("the pouch");
        one.send(item_option4(pouch, slot)).await;
        one.until_pinging(Duration::from_secs(15), what, |c| {
            c.slot_of(93, pouch).is_none() && !nearest_npcs(c, &[npc]).is_empty()
        })
        .await;
        one.pump(Duration::from_secs(2)).await;
    }
    async fn dismiss(one: &mut Client, npc: i32, what: &str) {
        one.send(if_button(196, 662, 53, -1)).await;
        one.until_pinging(Duration::from_secs(10), what, |c| {
            nearest_npcs(c, &[npc]).is_empty()
        })
        .await;
        one.pump(Duration::from_secs(1)).await;
    }

    // Albino rat: Cheese Feast, then the tab's withdraw-all.
    summon(&mut one, 12067, 6847, "the albino rat summoned").await;
    let from = one.messages.len();
    one.send(if_button(155, 662, 65, -1)).await;
    one.until_pinging(Duration::from_secs(10), "Cheese Feast", |c| {
        held(c, 12430) == 4 && said(c, from, "Your familiar has produced items.")
    })
    .await;
    one.pump(Duration::from_secs(5)).await;
    one.send(if_button(155, 662, 67, -1)).await;
    one.until_pinging(Duration::from_secs(10), "the cheese withdrawn", |c| {
        held(c, 1985) == 4
    })
    .await;
    eprintln!("famskill: the albino rat produced four cheese");
    dismiss(&mut one, 6847, "the albino rat dismissed").await;

    // Granite crab: Stony Shell, then net fishing with the crab out.
    summon(&mut one, 12009, 6796, "the granite crab summoned").await;
    let defence = level(&one, 1);
    one.send(if_button(155, 662, 65, -1)).await;
    one.until_pinging(Duration::from_secs(10), "Stony Shell", |c| {
        held(c, 12533) == 4 && level(c, 1) == defence + 4
    })
    .await;
    let spot = |c: &Client| {
        c.npcs
            .actors
            .iter()
            .find(|(_, n)| n.type_id == 316)
            .map(|(i, _)| *i as i32)
    };
    one.until_pinging(Duration::from_secs(15), "a net fishing spot", |c| {
        spot(c).is_some()
    })
    .await;
    let index = spot(&one).unwrap();
    let from = one.messages.len();
    one.send(npc_option1(index)).await;
    one.until_pinging(Duration::from_secs(20), "the cast", |c| {
        said(c, from, "You cast out your net...")
    })
    .await;
    one.until_pinging(Duration::from_secs(300), "shrimps with the crab out", |c| {
        held(c, 317) >= 2
    })
    .await;
    let produced = one.messages[from..]
        .iter()
        .filter(|(_, m)| m == "Your familar has produced an item.")
        .count();
    eprintln!(
        "famskill: Stony Shell raised Defence {defence} -> {}; net fishing with the crab caught shrimps (the crab produced {produced} items)",
        level(&one, 1)
    );
    one.send(frame(93, &[])).await;
    one.pump(Duration::from_secs(2)).await;
    dismiss(&mut one, 6796, "the granite crab dismissed").await;

    // Magpie: Thieving Fingers.
    summon(&mut one, 12041, 6824, "the magpie summoned").await;
    let thieving = level(&one, 17);
    one.send(if_button(155, 662, 65, -1)).await;
    one.until_pinging(Duration::from_secs(10), "Thieving Fingers", |c| {
        held(c, 12426) == 4 && level(c, 17) == thieving + 2
    })
    .await;
    eprintln!(
        "famskill: Thieving Fingers raised Thieving {thieving} -> {}",
        level(&one, 17)
    );
    dismiss(&mut one, 6824, "the magpie dismissed").await;

    // Ibis: Fish Rain.
    summon(&mut one, 12531, 6991, "the ibis summoned").await;
    let here = one.position();
    let fish = |c: &Client| -> Vec<i32> {
        let mut found = Vec::new();
        for dx in 0..2 {
            for dy in 0..2 {
                found.extend(
                    c.ground_ids([here[0] + dx, here[1] + dy, here[2]])
                        .into_iter()
                        .filter(|id| [317, 363, 341, 353].contains(id)),
                );
            }
        }
        found
    };
    one.send(if_button(155, 662, 65, -1)).await;
    one.until_pinging(Duration::from_secs(10), "Fish Rain", |c| {
        held(c, 12424) == 4 && !fish(c).is_empty()
    })
    .await;
    eprintln!(
        "famskill: Fish Rain dropped {:?} around {here:?}",
        fish(&one)
    );
    dismiss(&mut one, 6991, "the ibis dismissed").await;
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// Four more familiar classes (docs/summoning.md, "Other familiar classes"),
/// each special from the tab's button (the owner is the special's node):
/// - the bloated leech's Blood Drain raises the drained Attack (2 -> 2 +
///   ceil(10 * 0.2)) and hits the owner for 1 to 5 (`random(1, 5)`);
/// - the unicorn stallion's Healing Aura heals 15% of 20 lifepoints;
/// - out of combat the smoke devil's Dust Cloud is refused with the
///   owner-attackable message and the spirit Tz-Kih's Fireball Assault finds
///   only the owner and itself: both keep their scrolls.
async fn familiar_support_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_save_with(
        &players,
        "traceone",
        "famsupport",
        [3088, 3228, 0],
        &[
            (0, 12061, 1),
            (1, 12444, 5),
            (2, 12039, 1),
            (3, 12434, 5),
            (4, 12085, 1),
            (5, 12468, 5),
            (6, 12808, 1),
            (7, 12839, 5),
        ],
        |save| {
            save["quests"]["questStages"]
                .as_array_mut()
                .expect("the save's quest stages")
                .push(serde_json::json!({"questId": "146", "questStage": "100"}));
            for (skill, stat, dynamic) in [(23, "99", "99"), (0, "10", "2"), (3, "20", "20")] {
                save["skills"][skill]["static"] = Value::String(stat.into());
                save["skills"][skill]["dynamic"] = Value::String(dynamic.into());
            }
            save["skills"][3]["lifepoints"] = Value::String("20".into());
            // ImpactHandler.handleImpact misses every hit on a player who
            // has not finished the tutorial.
            save.as_object_mut()
                .unwrap()
                .entry("attributes")
                .or_insert_with(|| Value::Array(vec![]))
                .as_array_mut()
                .unwrap()
                .push(
                    serde_json::json!({"key": "tutorial:complete", "type": "bool", "value": true}),
                );
        },
    );
    // The tutorial is complete: the welcome screen first.
    let mut one = enter_welcomed(address, "famsupport", 8).await;
    let held = |c: &Client, id: i32| -> i32 {
        c.containers
            .get(&93)
            .map(|slots| {
                slots
                    .values()
                    .filter(|(item, _)| *item == id)
                    .map(|(_, amount)| *amount)
                    .sum()
            })
            .unwrap_or(0)
    };
    let said =
        |c: &Client, from: usize, what: &str| c.messages[from..].iter().any(|(_, m)| m == what);
    let level = |c: &Client, skill: i32| c.skills.get(&skill).map_or(-1, |s| s.0);
    async fn summon(one: &mut Client, pouch: i32, npc: i32, what: &str) {
        let slot = one.slot_of(93, pouch).expect("the pouch");
        one.send(item_option4(pouch, slot)).await;
        one.until_pinging(Duration::from_secs(15), what, |c| {
            c.slot_of(93, pouch).is_none() && !nearest_npcs(c, &[npc]).is_empty()
        })
        .await;
        one.pump(Duration::from_secs(2)).await;
    }
    async fn dismiss(one: &mut Client, npc: i32, what: &str) {
        one.send(if_button(196, 662, 53, -1)).await;
        one.until_pinging(Duration::from_secs(10), what, |c| {
            nearest_npcs(c, &[npc]).is_empty()
        })
        .await;
        one.pump(Duration::from_secs(1)).await;
    }

    // Bloated leech: Blood Drain.
    summon(&mut one, 12061, 6843, "the bloated leech summoned").await;
    assert_eq!(level(&one, 0), 2, "the drained Attack");
    let before = level(&one, 3);
    one.send(if_button(155, 662, 65, -1)).await;
    one.until_pinging(Duration::from_secs(10), "Blood Drain", |c| {
        held(c, 12444) == 4 && level(c, 0) >= 4 && level(c, 3) < before
    })
    .await;
    let hitpoints = level(&one, 3);
    assert!(
        (before - 5..before).contains(&hitpoints),
        "a hit of 1 to 5: {before} -> {hitpoints}"
    );
    eprintln!(
        "famsupport: Blood Drain raised Attack 2 -> {}, lifepoints {before} -> {hitpoints}",
        level(&one, 0)
    );
    dismiss(&mut one, 6843, "the bloated leech dismissed").await;

    // Unicorn stallion: Healing Aura.
    summon(&mut one, 12039, 6822, "the unicorn stallion summoned").await;
    let hitpoints = level(&one, 3);
    one.send(if_button(155, 662, 65, -1)).await;
    one.until_pinging(Duration::from_secs(10), "Healing Aura", |c| {
        held(c, 12434) == 4 && level(c, 3) > hitpoints
    })
    .await;
    // (int) (getMaximumLifepoints() * 0.15): 3 of 20.
    assert_eq!(
        level(&one, 3),
        (hitpoints + 3).min(20),
        "Healing Aura from {hitpoints}"
    );
    eprintln!(
        "famsupport: Healing Aura healed {hitpoints} -> {}",
        level(&one, 3)
    );
    dismiss(&mut one, 6822, "the unicorn stallion dismissed").await;

    // Smoke devil: Dust Cloud out of combat.
    summon(&mut one, 12085, 6865, "the smoke devil summoned").await;
    let from = one.messages.len();
    one.send(if_button(155, 662, 65, -1)).await;
    one.until_pinging(Duration::from_secs(10), "Dust Cloud refused", |c| {
        said(
            c,
            from,
            "Your familiar cannot fight whilst you are not in combat.",
        )
    })
    .await;
    one.pump(Duration::from_secs(2)).await;
    assert_eq!(held(&one, 12468), 5, "the dust cloud scroll is kept");
    eprintln!("famsupport: Dust Cloud refused out of combat");
    dismiss(&mut one, 6865, "the smoke devil dismissed").await;

    // Spirit Tz-Kih: Fireball Assault with no target.
    summon(&mut one, 12808, 7361, "the spirit tz-kih summoned").await;
    let from = one.messages.len();
    one.send(if_button(155, 662, 65, -1)).await;
    one.pump(Duration::from_secs(3)).await;
    assert_eq!(
        held(&one, 12839),
        5,
        "the fireball assault scroll is kept: {:?}",
        &one.messages[from..]
    );
    eprintln!(
        "famsupport: Fireball Assault kept its scroll ({:?})",
        &one.messages[from..]
    );
    dismiss(&mut one, 7361, "the spirit tz-kih dismissed").await;
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The combat classes of `specials/combat.rs` (docs/summoning.md): the
/// spirit scorpion's Venom Shot charges it and answers false (the scroll is
/// kept), a second cast says it is already charging; the giant chinchompa's
/// Explode refuses outside combat; the void spinner's Call to Arms locks the
/// owner and teleports them to the Void Knights' Outpost (2659, 2658) on
/// the pulse's third run, using the scroll.
async fn familiar_void_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_save_with(
        &players,
        "traceone",
        "famvoid",
        [3088, 3228, 0],
        &[
            (0, 12055, 1),
            (1, 12432, 5),
            (2, 12800, 1),
            (3, 12834, 5),
            (4, 12780, 1),
            (5, 12443, 5),
        ],
        |save| {
            save["quests"]["questStages"]
                .as_array_mut()
                .expect("the save's quest stages")
                .push(serde_json::json!({"questId": "146", "questStage": "100"}));
            save["skills"][23]["static"] = Value::String("99".into());
            save["skills"][23]["dynamic"] = Value::String("99".into());
        },
    );
    let mut one = enter(address, "famvoid").await;
    let held = |c: &Client, id: i32| -> i32 {
        c.containers
            .get(&93)
            .map(|slots| {
                slots
                    .values()
                    .filter(|(item, _)| *item == id)
                    .map(|(_, amount)| *amount)
                    .sum()
            })
            .unwrap_or(0)
    };
    let said =
        |c: &Client, from: usize, what: &str| c.messages[from..].iter().any(|(_, m)| m == what);
    async fn summon(one: &mut Client, pouch: i32, npc: i32, what: &str) {
        let slot = one.slot_of(93, pouch).expect("the pouch");
        one.send(item_option4(pouch, slot)).await;
        one.until_pinging(Duration::from_secs(15), what, |c| {
            c.slot_of(93, pouch).is_none() && !nearest_npcs(c, &[npc]).is_empty()
        })
        .await;
        one.pump(Duration::from_secs(2)).await;
    }
    async fn dismiss(one: &mut Client, npc: i32, what: &str) {
        one.send(if_button(196, 662, 53, -1)).await;
        one.until_pinging(Duration::from_secs(10), what, |c| {
            nearest_npcs(c, &[npc]).is_empty()
        })
        .await;
        one.pump(Duration::from_secs(1)).await;
    }

    // Spirit scorpion: Venom Shot charges it and answers false.
    summon(&mut one, 12055, 6837, "the spirit scorpion summoned").await;
    let from = one.messages.len();
    one.send(if_button(155, 662, 65, -1)).await;
    one.pump(Duration::from_secs(3)).await;
    assert_eq!(
        held(&one, 12432),
        5,
        "Venom Shot answers false: the scroll is kept ({:?})",
        &one.messages[from..]
    );
    one.send(if_button(155, 662, 65, -1)).await;
    one.until_pinging(Duration::from_secs(10), "already charging", |c| {
        said(c, from, "Your familiar is already charging its attack!")
    })
    .await;
    eprintln!("famvoid: Venom Shot charged the scorpion");
    dismiss(&mut one, 6837, "the spirit scorpion dismissed").await;

    // Giant chinchompa: Explode outside combat.
    summon(&mut one, 12800, 7353, "the giant chinchompa summoned").await;
    let from = one.messages.len();
    one.send(if_button(155, 662, 65, -1)).await;
    one.until_pinging(Duration::from_secs(10), "Explode refused", |c| {
        said(
            c,
            from,
            "Your familiar cannot fight whilst you are not in combat.",
        )
    })
    .await;
    one.pump(Duration::from_secs(2)).await;
    assert_eq!(held(&one, 12834), 5, "the explode scroll is kept");
    eprintln!("famvoid: Explode refused out of combat");
    dismiss(&mut one, 7353, "the giant chinchompa dismissed").await;

    // Void spinner: Call to Arms.
    summon(&mut one, 12780, 7333, "the void spinner summoned").await;
    one.send(if_button(155, 662, 65, -1)).await;
    one.until_pinging(
        Duration::from_secs(10),
        "the call to arms scroll used",
        |c| held(c, 12443) == 4,
    )
    .await;
    one.until_pinging(Duration::from_secs(15), "Call to Arms", |c| {
        c.position() == [2659, 2658, 0]
    })
    .await;
    assert_eq!(held(&one, 12443), 4, "the call to arms scroll is used");
    eprintln!("famvoid: Call to Arms teleported to {:?}", one.position());
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The three dropping familiars (docs/summoning.md, "Three dropping
/// classes"):
/// - Macaw (12071): Herbcall uses a scroll and drops one grimy herb under
///   the macaw five ticks later; a second cast within a minute is refused
///   with the original's message and keeps the scroll.
/// - Fruit bat (12033): Fruitfall uses a scroll (nine draws in ten drop a
///   papaya around the owner four ticks later); a second cast before the
///   owner's "fruit-bat" attribute passes answers false and keeps the
///   scroll.
/// - Spirit spider (12059): Egg Spawn uses a scroll (`random(8)` tries at
///   red spiders' eggs around the owner).
async fn familiar_drops_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_save_with(
        &players,
        "traceone",
        "famdrops",
        [3088, 3228, 0],
        &[
            (0, 12071, 1),
            (1, 12422, 5),
            (2, 12033, 1),
            (3, 12423, 5),
            (4, 12059, 1),
            (5, 12428, 5),
        ],
        |save| {
            save["quests"]["questStages"]
                .as_array_mut()
                .expect("the save's quest stages")
                .push(serde_json::json!({"questId": "146", "questStage": "100"}));
            save["skills"][23]["static"] = Value::String("99".into());
            save["skills"][23]["dynamic"] = Value::String("99".into());
        },
    );
    let mut one = enter(address, "famdrops").await;
    let held = |c: &Client, id: i32| -> i32 {
        c.containers
            .get(&93)
            .map(|slots| {
                slots
                    .values()
                    .filter(|(item, _)| *item == id)
                    .map(|(_, amount)| *amount)
                    .sum()
            })
            .unwrap_or(0)
    };
    let said =
        |c: &Client, from: usize, what: &str| c.messages[from..].iter().any(|(_, m)| m == what);
    // The ground items of the given ids within 3 tiles of the player.
    let around = |c: &Client, ids: &[i32]| -> Vec<i32> {
        let here = c.position();
        let mut found = Vec::new();
        for dx in -3..=3 {
            for dy in -3..=3 {
                found.extend(
                    c.ground_ids([here[0] + dx, here[1] + dy, here[2]])
                        .into_iter()
                        .filter(|id| ids.contains(id)),
                );
            }
        }
        found
    };
    async fn summon(one: &mut Client, pouch: i32, npc: i32, what: &str) {
        let slot = one.slot_of(93, pouch).expect("the pouch");
        one.send(item_option4(pouch, slot)).await;
        one.until_pinging(Duration::from_secs(15), what, |c| {
            c.slot_of(93, pouch).is_none() && !nearest_npcs(c, &[npc]).is_empty()
        })
        .await;
        one.pump(Duration::from_secs(2)).await;
    }
    async fn dismiss(one: &mut Client, npc: i32, what: &str) {
        one.send(if_button(196, 662, 53, -1)).await;
        one.until_pinging(Duration::from_secs(10), what, |c| {
            nearest_npcs(c, &[npc]).is_empty()
        })
        .await;
        one.pump(Duration::from_secs(1)).await;
    }
    const HERBS: [i32; 15] = [
        249, 251, 253, 255, 257, 2998, 12172, 259, 261, 263, 3000, 265, 2481, 267, 269,
    ];

    // Macaw: Herbcall, then the one-minute refusal.
    summon(&mut one, 12071, 6851, "the macaw summoned").await;
    one.send(if_button(155, 662, 65, -1)).await;
    one.until_pinging(Duration::from_secs(10), "Herbcall", |c| {
        held(c, 12422) == 4 && !around(c, &HERBS).is_empty()
    })
    .await;
    eprintln!("famdrops: Herbcall dropped {:?}", around(&one, &HERBS));
    let from = one.messages.len();
    one.send(if_button(155, 662, 65, -1)).await;
    one.until_pinging(Duration::from_secs(10), "Herbcall refused", |c| {
        said(
            c,
            from,
            "You must wait one minute until using the macaws special again.",
        )
    })
    .await;
    one.pump(Duration::from_secs(1)).await;
    assert_eq!(
        held(&one, 12422),
        4,
        "the refused Herbcall keeps its scroll"
    );
    dismiss(&mut one, 6851, "the macaw dismissed").await;

    // Fruit bat: Fruitfall, and a second cast before the attribute passes.
    summon(&mut one, 12033, 6817, "the fruit bat summoned").await;
    let masks = one.npc_masks.len();
    one.send(if_button(155, 662, 65, -1)).await;
    one.until_pinging(Duration::from_secs(10), "Fruitfall", |c| {
        held(c, 12423) == 4
    })
    .await;
    one.send(if_button(155, 662, 65, -1)).await;
    one.pump(Duration::from_secs(4)).await;
    assert_eq!(
        held(&one, 12423),
        4,
        "Fruitfall within five ticks answers false and keeps its scroll"
    );
    // animate(8320), then animate(8321, 3): a world pulse three ticks
    // later, so both animations reach the client, each with delay 0.
    let anims: Vec<[i32; 2]> = one.npc_masks[masks..]
        .iter()
        .filter_map(|(_, m)| m.animation)
        .filter(|[a, _]| *a == 8320 || *a == 8321)
        .collect();
    assert_eq!(
        anims,
        vec![[8320, 0], [8321, 0]],
        "Fruitfall's animation, then the delayed splatter"
    );
    eprintln!(
        "famdrops: Fruitfall dropped {:?}",
        around(&one, &[5972, 2108, 2114, 2102, 2120, 1963])
    );
    dismiss(&mut one, 6817, "the fruit bat dismissed").await;

    // Spirit spider: Egg Spawn.
    summon(&mut one, 12059, 6841, "the spirit spider summoned").await;
    one.send(if_button(155, 662, 65, -1)).await;
    one.until_pinging(Duration::from_secs(10), "Egg Spawn", |c| {
        held(c, 12428) == 4
    })
    .await;
    one.pump(Duration::from_secs(1)).await;
    eprintln!("famdrops: Egg Spawn dropped {:?}", around(&one, &[223]));
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The incubator (docs/summoning.md, "The incubator"): Yanille's incubator
/// (28352 at 2581, 3079, the one the cache's map places; varbit 4221 shows
/// the "Take-egg"/"Inspect" incubator 28359 when it is 1).
/// - A penguin egg used on it is taken and the varbit is set; "Inspect"
///   names the egg, "Take-egg" refuses an unfinished one, and the logout
///   save holds the egg's row (`incubation.eggs`) with its end time 30
///   minutes (3,000 ticks) after the use.
/// - A save whose egg's end time has passed: the parse's `onRegister` sets
///   the varbit, the timer's first run (50 ticks after the login) says the
///   egg has hatched, "Inspect" says so, and "Take-egg" hands over the baby
///   penguin.
async fn incubator_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    const INCUBATOR: i32 = 28352;
    const AT: [i32; 2] = [2581, 3079];
    const EGG: i32 = 12483;
    const PENGUIN: i32 = 12481;
    let players = saves.join("players");
    let varbit = cache_varbit(4221);
    let said = |c: &Client, from: usize, f: &dyn Fn(&str) -> bool| {
        c.messages[from..].iter().any(|(_, m)| f(m))
    };

    write_save(
        &players,
        "traceone",
        "incubone",
        [2581, 3081, 0],
        &[(0, EGG, 1)],
    );
    let mut one = enter(address, "incubone").await;
    let start = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64;
    one.send(use_with_scenery(EGG, 0, INCUBATOR, AT[0], AT[1]))
        .await;
    one.until_pinging(Duration::from_secs(20), "the egg in the incubator", |c| {
        c.slot_of(93, EGG).is_none() && client_varbit(c, varbit) == Some(1)
    })
    .await;
    let from = one.messages.len();
    one.send(scenery_option(2, INCUBATOR, AT[0], AT[1])).await;
    one.until_pinging(Duration::from_secs(10), "Inspect", |c| {
        said(c, from, &|m| {
            m.starts_with("There is currently") && m.ends_with("egg incubating.")
        })
    })
    .await;
    let from = one.messages.len();
    one.send(scenery_option(1, INCUBATOR, AT[0], AT[1])).await;
    one.until_pinging(Duration::from_secs(10), "Take-egg refused", |c| {
        said(c, from, &|m| m == "That egg hasn't finished incubating!")
    })
    .await;
    let before = save_stamp(&players, "incubone");
    one.writer.close(1000, "logout").await.unwrap();
    let save = logout_save(
        &players,
        "incubone",
        before,
        "the incubating egg",
        None,
        |s| s["core_data"]["timers"]["incubation"]["eggs"].is_array(),
    )
    .await;
    let row = &save["core_data"]["timers"]["incubation"]["eggs"][0];
    assert_eq!(row[0], "10288", "the egg's region: {row}");
    assert_eq!(row[1], "0", "a penguin egg: {row}");
    assert_eq!(row[3], false, "not finished: {row}");
    let end: i64 = row[2].as_str().unwrap().parse().unwrap();
    assert!(
        (start + 1_800_000..start + 1_800_000 + 60_000).contains(&end),
        "the end time {end} is 30 minutes after the use ({start})"
    );
    eprintln!("incubator: the penguin egg went in, Inspect and Take-egg answered, saved {row}");

    write_save_with(
        &players,
        "traceone",
        "incubtwo",
        // West of the incubator, where the egg's use walks the first
        // player (an option clicked from 2581, 3081 stops the walk at
        // 2578, 3081 without arriving; not investigated here).
        [2580, 3079, 0],
        &[],
        |save| {
            save["core_data"]["timers"] =
                serde_json::json!({"incubation": {"eggs": [["10288", "0", "1000", false]]}});
        },
    );
    let mut two = enter(address, "incubtwo").await;
    two.until_pinging(Duration::from_secs(10), "the parsed egg's varbit", |c| {
        client_varbit(c, varbit) == Some(1)
    })
    .await;
    two.until_pinging(Duration::from_secs(60), "the egg hatched", |c| {
        said(c, 0, &|m| m.contains("egg has finished hatching."))
    })
    .await;
    let from = two.messages.len();
    two.send(scenery_option(2, INCUBATOR, AT[0], AT[1])).await;
    two.until_pinging(Duration::from_secs(15), "Inspect of the hatched egg", |c| {
        said(c, from, &|m| m == "The egg inside has finished incubating.")
    })
    .await;
    let from = two.messages.len();
    two.send(scenery_option(1, INCUBATOR, AT[0], AT[1])).await;
    two.until_pinging(Duration::from_secs(15), "the baby penguin taken", |c| {
        c.slot_of(93, PENGUIN).is_some() && client_varbit(c, varbit) == Some(0)
    })
    .await;
    assert!(
        said(&two, from, &|m| m.starts_with("You take your ")
            && m.ends_with(" out of the incubator.")),
        "the take message: {:?}",
        &two.messages[from..]
    );
    eprintln!("incubator: the parsed egg hatched and the baby penguin was taken out");
    two.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// A familiar's skill boost and a forager's production (docs/summoning.md,
/// "Skilling familiars"):
/// - Hunter: the arctic bear (Hunter +7) and the spirit larupia (Hunter +5)
///   carry their boost (`FamiliarManager.getBoost`), but the pinned Hunter
///   reads only the static level (no Hunter code calls `getBoost`): with
///   Hunter 22 and either summoned at the Piscatoris ferrets, "lay" on a
///   box trap (level 27) is still refused, and the Hunter level the skill
///   tab shows is unchanged.
/// - Fishing with a granite crab (a forager) at Draynor's net spot: its
///   passive produces a fish into its container ("Your familar has
///   produced an item."), and the tab's withdraw-all hands it over (cod,
///   pike, seaweed or an oyster).
async fn familiar_boosts_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let summoner = |save: &mut Value| {
        save["quests"]["questStages"]
            .as_array_mut()
            .expect("the save's quest stages")
            .push(serde_json::json!({"questId": "146", "questStage": "100"}));
        save["skills"][23]["static"] = Value::String("99".into());
        save["skills"][23]["dynamic"] = Value::String("99".into());
    };
    async fn summon(one: &mut Client, pouch: i32, npc: i32, what: &str) {
        let slot = one.slot_of(93, pouch).expect("the pouch");
        one.send(item_option4(pouch, slot)).await;
        one.until_pinging(Duration::from_secs(15), what, |c| {
            c.slot_of(93, pouch).is_none() && !nearest_npcs(c, &[npc]).is_empty()
        })
        .await;
        one.pump(Duration::from_secs(2)).await;
    }
    async fn dismiss(one: &mut Client, npc: i32, what: &str) {
        one.send(if_button(196, 662, 53, -1)).await;
        one.until_pinging(Duration::from_secs(10), what, |c| {
            nearest_npcs(c, &[npc]).is_empty()
        })
        .await;
        one.pump(Duration::from_secs(1)).await;
    }
    let level = |c: &Client, skill: i32| c.skills.get(&skill).map_or(-1, |s| s.0);

    // Hunter: the boost does not open the box trap's level 27.
    write_save_with(
        &players,
        "traceone",
        "fambear",
        [2314, 3506, 0],
        &[(0, 12057, 1), (1, 12784, 1), (2, 10008, 1)],
        |save| {
            summoner(save);
            save["skills"][21]["static"] = Value::String("22".into());
            save["skills"][21]["dynamic"] = Value::String("22".into());
        },
    );
    let mut one = enter(address, "fambear").await;
    for (pouch, npc, name) in [
        (12057, 6839, "arctic bear"),
        (12784, 7337, "spirit larupia"),
    ] {
        summon(&mut one, pouch, npc, name).await;
        let hunter = level(&one, 21);
        let from = one.messages.len();
        let slot = one.slot_of(93, 10008).expect("the box trap");
        one.send(item_option1(10008, slot)).await;
        one.until_pinging(Duration::from_secs(10), "the box trap refused", |c| {
            c.messages[from..]
                .iter()
                .any(|(_, m)| m.starts_with("You need a Hunter level of at least 27"))
        })
        .await;
        assert_eq!(level(&one, 21), 22, "the Hunter level stays 22");
        assert_eq!(one.slot_of(93, 10008), Some(slot), "the box trap is kept");
        eprintln!(
            "familiarboosts: with the {name} (Hunter boost on the object) Hunter {hunter} still refuses the box trap (level 27)"
        );
        dismiss(&mut one, npc, "dismissed").await;
    }
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // A forager's production: the granite crab while net fishing.
    write_save_with(
        &players,
        "traceone",
        "famcrab",
        [3088, 3228, 0],
        &[(0, 12009, 1), (1, 303, 1)],
        summoner,
    );
    let mut one = enter(address, "famcrab").await;
    summon(&mut one, 12009, 6796, "the granite crab summoned").await;
    let spot = |c: &Client| {
        c.npcs
            .actors
            .iter()
            .find(|(_, n)| n.type_id == 316)
            .map(|(i, _)| *i as i32)
    };
    one.until_pinging(Duration::from_secs(15), "a net fishing spot", |c| {
        spot(c).is_some()
    })
    .await;
    let from = one.messages.len();
    let index = spot(&one).unwrap();
    one.send(npc_option1(index)).await;
    let produced = "Your familar has produced an item.";
    let deadline = Instant::now() + Duration::from_secs(400);
    let mut ping = Instant::now();
    while !one.messages[from..].iter().any(|(_, m)| m == produced) {
        assert!(
            Instant::now() < deadline,
            "the crab produced nothing while fishing"
        );
        assert!(!one.closed, "famcrab was disconnected");
        one.pump_pinging(&mut ping, Duration::from_millis(200))
            .await;
        // Fishing stops when the inventory fills: drop the shrimps and cast again.
        let shrimps = one.slot_of(93, 317);
        let used = one
            .containers
            .get(&93)
            .map_or(0, |s| s.values().filter(|(item, _)| *item > 0).count());
        if used >= 27 {
            if let Some(slot) = shrimps {
                one.send(item_option5(317, slot)).await;
                one.pump(Duration::from_millis(700)).await;
            }
            if let Some(index) = spot(&one) {
                one.send(npc_option1(index)).await;
            }
        }
    }
    // Withdraw-all from the tab (one slot at least is free).
    one.pump(Duration::from_secs(1)).await;
    let fish = [341, 349, 401, 407];
    let count = |c: &Client| -> i32 {
        fish.iter()
            .map(|id| c.slot_of(93, *id).map_or(0, |_| 1))
            .sum()
    };
    let before = count(&one);
    one.send(if_button(155, 662, 67, -1)).await;
    one.until_pinging(
        Duration::from_secs(10),
        "the produced fish withdrawn",
        |c| count(c) > before,
    )
    .await;
    eprintln!(
        "familiarboosts: the granite crab produced {:?} while net fishing",
        fish.iter()
            .filter(|id| one.slot_of(93, **id).is_some())
            .collect::<Vec<_>>()
    );
    dismiss(&mut one, 6796, "the granite crab dismissed").await;
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The familiar classes ported after the first eighteen (docs/summoning.md,
/// "Other familiar classes"): a character with Summoning 99 and Wolf
/// Whistle done in Draynor summons each, uses its special from the tab's
/// special button (the owner as the node) and checks what it did:
/// - the war tortoise's Testudo: Defence +9;
/// - the obsidian golem's Volcanic Strength: Strength +9;
/// - the spirit terrorbird's Tireless Run: Agility +2;
/// - the fire titan's Titan's Constitution: lifepoints +8 past the
///   maximum, then Defence raised by an eighth;
/// - the abyssal lurker's Abyssal Stealth: Thieving +4 (Agility to the
///   static level + 4, below the terrorbird's boost); then
///   "Store" refuses a log ("Your familiar can only hold unnoted essence.").
///
/// Each special uses one scroll.
async fn familiar_classes_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let at = [3088, 3228, 0];
    write_save_with(
        &players,
        "traceone",
        "famclass",
        at,
        &[
            (0, 12031, 1),
            (1, 12439, 5),
            (2, 12792, 1),
            (3, 12826, 5),
            (4, 12007, 1),
            (5, 12441, 5),
            (6, 12802, 1),
            (7, 12824, 5),
            (8, 12037, 1),
            (9, 12427, 5),
            (10, 1511, 1),
        ],
        |save| {
            save["quests"]["questStages"]
                .as_array_mut()
                .expect("the save's quest stages")
                .push(serde_json::json!({"questId": "146", "questStage": "100"}));
            save["skills"][23]["static"] = Value::String("99".into());
            save["skills"][23]["dynamic"] = Value::String("99".into());
        },
    );
    let mut one = enter(address, "famclass").await;
    let held = |c: &Client, id: i32| -> i32 {
        c.containers
            .get(&93)
            .map(|slots| {
                slots
                    .values()
                    .filter(|(item, _)| *item == id)
                    .map(|(_, amount)| *amount)
                    .sum()
            })
            .unwrap_or(0)
    };
    let said =
        |c: &Client, from: usize, what: &str| c.messages[from..].iter().any(|(_, m)| m == what);
    let level = |c: &Client, skill: i32| c.skills.get(&skill).map_or(-1, |s| s.0);
    async fn summon(one: &mut Client, pouch: i32, npc: i32, what: &str) {
        let slot = one.slot_of(93, pouch).expect("the pouch");
        one.send(item_option4(pouch, slot)).await;
        one.until_pinging(Duration::from_secs(15), what, |c| {
            c.slot_of(93, pouch).is_none() && !nearest_npcs(c, &[npc]).is_empty()
        })
        .await;
        one.pump(Duration::from_secs(2)).await;
    }
    async fn dismiss(one: &mut Client, npc: i32, what: &str) {
        one.send(if_button(196, 662, 53, -1)).await;
        one.until_pinging(Duration::from_secs(10), what, |c| {
            nearest_npcs(c, &[npc]).is_empty()
        })
        .await;
        one.pump(Duration::from_secs(1)).await;
    }

    // War tortoise: Testudo.
    summon(&mut one, 12031, 6815, "the war tortoise summoned").await;
    let defence = level(&one, 1);
    one.send(if_button(155, 662, 65, -1)).await;
    one.until_pinging(Duration::from_secs(10), "Testudo", |c| {
        held(c, 12439) == 4 && level(c, 1) == defence + 9
    })
    .await;
    eprintln!(
        "famclass: Testudo raised Defence {defence} -> {}",
        level(&one, 1)
    );
    dismiss(&mut one, 6815, "the war tortoise dismissed").await;

    // Obsidian golem: Volcanic Strength.
    summon(&mut one, 12792, 7345, "the obsidian golem summoned").await;
    let strength = level(&one, 2);
    one.send(if_button(155, 662, 65, -1)).await;
    one.until_pinging(Duration::from_secs(10), "Volcanic Strength", |c| {
        held(c, 12826) == 4 && level(c, 2) == strength + 9
    })
    .await;
    eprintln!(
        "famclass: Volcanic Strength raised Strength {strength} -> {}",
        level(&one, 2)
    );
    dismiss(&mut one, 7345, "the obsidian golem dismissed").await;

    // Spirit terrorbird: Tireless Run.
    summon(&mut one, 12007, 6794, "the spirit terrorbird summoned").await;
    let agility = level(&one, 16);
    one.send(if_button(155, 662, 65, -1)).await;
    one.until_pinging(Duration::from_secs(10), "Tireless Run", |c| {
        held(c, 12441) == 4 && level(c, 16) == agility + 2
    })
    .await;
    eprintln!(
        "famclass: Tireless Run raised Agility {agility} -> {}",
        level(&one, 16)
    );
    dismiss(&mut one, 6794, "the spirit terrorbird dismissed").await;

    // Fire titan: Titan's Constitution.
    summon(&mut one, 12802, 7355, "the fire titan summoned").await;
    let hitpoints = level(&one, 3);
    let defence = level(&one, 1);
    one.send(if_button(155, 662, 65, -1)).await;
    one.until_pinging(Duration::from_secs(10), "Titan's Constitution", |c| {
        held(c, 12824) == 4 && level(c, 3) == hitpoints + 8
    })
    .await;
    eprintln!(
        "famclass: Titan's Constitution: lifepoints {hitpoints} -> {}, Defence {defence} -> {}",
        level(&one, 3),
        level(&one, 1)
    );
    dismiss(&mut one, 7355, "the fire titan dismissed").await;

    // Abyssal lurker: Abyssal Stealth, then a log refused by "Store".
    summon(&mut one, 12037, 6820, "the abyssal lurker summoned").await;
    let agility = level(&one, 16);
    let thieving = level(&one, 17);
    one.send(if_button(155, 662, 65, -1)).await;
    one.until_pinging(Duration::from_secs(10), "Abyssal Stealth", |c| {
        held(c, 12427) == 4 && level(c, 17) == thieving + 4
    })
    .await;
    // Skills.updateLevel(skill, 4) caps at the static level + 4: the
    // Agility Tireless Run raised above it is set down to that cap.
    assert_eq!(level(&one, 16), (agility + 4).min(1 + 4), "Agility capped");
    let lurker = nearest_npcs(&one, &[6820])[0].0;
    let from = one.messages.len();
    let opened = one.opened.len();
    one.send(npc_option3(lurker as i32)).await;
    one.until_pinging(Duration::from_secs(15), "the store interface", |c| {
        c.opened[opened..].iter().any(|(_, id)| *id == 671)
    })
    .await;
    let slot = one.slot_of(93, 1511).expect("the log");
    one.send(if_button(155, 665, 0, slot)).await;
    one.until_pinging(Duration::from_secs(10), "the log refused", |c| {
        said(c, from, "Your familiar can only hold unnoted essence.")
    })
    .await;
    assert_eq!(held(&one, 1511), 1, "the log stays in the inventory");
    eprintln!(
        "famclass: Abyssal Stealth: Agility {agility} -> {}, Thieving {thieving} -> {}; the lurker refused a log",
        level(&one, 16),
        level(&one, 17)
    );
    dismiss(&mut one, 6820, "the abyssal lurker dismissed").await;
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// Summoning (the live world's familiars): a saved character with Wolf
/// Whistle complete (quest 146 at stage 100) and Summoning 13 in Lumbridge,
/// with a spirit wolf pouch (12047), a kitten (1555) and a thorny snail
/// pouch (12019).
/// - "Summon" on the pouch: the pouch goes, the spirit wolf (6829, a base NPC
///   made at runtime) appears beside the player, the summoning tab (662)
///   opens and varps 448 and 1174 are set; it follows a walk; after a
///   teleport to Edgeville and back it is called to the owner each time.
/// - Two relogs, watched by a second player: the save holds the familiar
///   (originalId, a drained timer, special points, lifepoints, the
///   location); it is restored beside the player and the watcher sees
///   exactly one wolf each time.
/// - "Dismiss now" (196 on 662:53) dismisses it.
/// - The thorny snail: summoned, the tab's withdraw-all answers "Your
///   familiar is not carrying any items."; the tab's special move without
///   a scroll is refused; "Store" (NPC option 3) opens the beast of burden
///   interface (671, container 30); Store-1 stores a log, Store-X 40 coins,
///   Withdraw-1 takes the log back, Withdraw-all the rest; dismissed with
///   the interface open (its close event closes the store tab).
/// - The kitten: dropped (DropListener's summon), it grows and gets hungry
///   for a few ticks, the save keeps it as currentPet with its details, a
///   relog restores it, bones used on it (FamiliarFeedPlugin) answer
///   "Nothing interesting happens.", raw shrimps are eaten ("Your pet
///   happily eats the Raw shrimps."), and "Pick-up" (NPC option 1) puts it
///   back.
/// - A save naming a familiar whose class is not installed (6873): the
///   login succeeds, nothing is spawned, and the save writes it back.
async fn familiar_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let start = [3222, 3222, 0];
    write_save_with(
        &players,
        "traceone",
        "famone",
        start,
        &[
            (0, 12047, 1),
            (1, 1555, 1),
            (2, 12019, 1),
            (3, 1511, 1),
            (4, 1511, 1),
            (5, 995, 100),
            (6, 526, 1),
            (7, 317, 1),
        ],
        |save| {
            save["quests"]["questStages"]
                .as_array_mut()
                .expect("the save's quest stages")
                .push(serde_json::json!({"questId": "146", "questStage": "100"}));
            // Summoning 13: the Thorny snail's level.
            save["skills"][23]["static"] = Value::String("13".into());
            save["skills"][23]["dynamic"] = Value::String("13".into());
            save["skills"][23]["experience"] = Value::String("2107.0".into());
        },
    );
    let mut one = enter(address, "famone").await;
    let near = |c: &Client, ids: &[i32], within: i32| {
        let here = c.position();
        nearest_npcs(c, ids).first().is_some_and(|(_, t)| {
            (t[0] - here[0]).abs() <= within && (t[1] - here[1]).abs() <= within
        })
    };
    let count = |c: &Client, id: i32| c.npcs.actors.values().filter(|n| n.type_id == id).count();
    let varp = |c: &Client, id: i32| {
        varps(c)
            .iter()
            .rev()
            .find(|(_, v, _)| *v == id)
            .map(|(_, _, value)| *value)
    };
    let said =
        |c: &Client, from: usize, what: &str| c.messages[from..].iter().any(|(_, m)| m == what);

    // Summon: "Summon" is the pouch's fourth option (ITEM_ACTION_4).
    one.send(item_option4(12047, 0)).await;
    one.until_pinging(Duration::from_secs(15), "the spirit wolf summoned", |c| {
        c.slot_of(93, 12047).is_none() && near(c, &[6829], 3)
    })
    .await;
    assert_eq!(varp(&one, 448), Some(12047), "varp 448: the pouch");
    assert_eq!(
        varp(&one, 1174),
        Some(6829),
        "varp 1174: the familiar's NPC"
    );
    assert!(
        one.opened.iter().any(|(_, id)| *id == 662),
        "the summoning tab opened: {:?}",
        one.opened
    );
    eprintln!(
        "famone: summoned the spirit wolf at {:?} (player at {:?})",
        nearest_npcs(&one, &[6829]).first(),
        one.position()
    );

    // It follows a walk.
    let target = [3215, 3222, 0];
    one.send(actions::worldspace_walk(target[0], target[1], false))
        .await;
    one.until_pinging(Duration::from_secs(20), "famone's walk", |c| {
        c.position() == target
    })
    .await;
    one.until_pinging(Duration::from_secs(15), "the spirit wolf following", |c| {
        near(c, &[6829], 3)
    })
    .await;
    eprintln!(
        "famone: walked to {target:?}; the spirit wolf followed to {:?}",
        nearest_npcs(&one, &[6829]).first()
    );

    // A teleport more than a region away: the familiar is called to the
    // owner (getSpawnLocation, then the walking queue's teleport).
    let far = [3093, 3493, 0];
    one.send(command(&format!("tele {} {} {}", far[0], far[1], far[2])))
        .await;
    one.until_pinging(Duration::from_secs(10), "famone in Edgeville", |c| {
        c.position() == far
    })
    .await;
    one.until_pinging(
        Duration::from_secs(30),
        "the spirit wolf called to Edgeville",
        |c| near(c, &[6829], 3),
    )
    .await;
    eprintln!(
        "famone: teleported to {far:?}; the spirit wolf came to {:?}",
        nearest_npcs(&one, &[6829]).first()
    );
    one.send(command(&format!(
        "tele {} {} {}",
        target[0], target[1], target[2]
    )))
    .await;
    one.until_pinging(Duration::from_secs(10), "famone back in Lumbridge", |c| {
        c.position() == target
    })
    .await;
    one.until_pinging(
        Duration::from_secs(30),
        "the spirit wolf called back to Lumbridge",
        |c| near(c, &[6829], 3),
    )
    .await;

    // A second player watches the relogs: one wolf, never a leaked NPC.
    write_save(&players, "traceone", "famtwo", [3217, 3222, 0], &[]);
    let mut two = enter(address, "famtwo").await;
    two.until_pinging(
        Duration::from_secs(10),
        "famtwo sees the spirit wolf",
        |c| count(c, 6829) == 1,
    )
    .await;

    for round in 1..=2 {
        // Log out: the save holds the familiar.
        let before = one.position();
        let earlier = save_stamp(&players, "famone");
        one.writer.close(1000, "logout").await.unwrap();
        two.until_pinging(
            Duration::from_secs(15),
            "the spirit wolf gone with famone",
            |c| count(c, 6829) == 0,
        )
        .await;
        let location = format!("{},{},{}", before[0], before[1], before[2]);
        let save = logout_save(
            &players,
            "famone",
            earlier,
            "the spirit wolf",
            Some(&mut two),
            |s| {
                s["core_data"]["location"] == location.as_str()
                    && s["familiarManager"]["familiar"]["originalId"] == "6829"
            },
        )
        .await;
        let familiar = &save["familiarManager"]["familiar"];
        assert_eq!(
            familiar["originalId"], "6829",
            "the saved familiar: {}",
            save["familiarManager"]
        );
        let ticks: i32 = familiar["ticks"].as_str().unwrap().parse().unwrap();
        assert!(
            (1..600).contains(&ticks),
            "the saved timer drained: {ticks}"
        );
        assert_eq!(familiar["specialPoints"], "60", "the saved special points");
        assert_eq!(familiar["lifepoints"], 15, "the saved lifepoints");
        assert_eq!(
            save["core_data"]["location"],
            format!("{},{},{}", before[0], before[1], before[2]),
            "the saved location"
        );
        eprintln!("famone (round {round}): saved {}", save["familiarManager"]);

        // Log back in: restored beside the player, and the watcher sees one.
        one = enter(address, "famone").await;
        one.until_pinging(Duration::from_secs(15), "the spirit wolf restored", |c| {
            near(c, &[6829], 3)
        })
        .await;
        assert_eq!(varp(&one, 448), Some(12047), "varp 448 after the login");
        two.until_pinging(
            Duration::from_secs(10),
            "famtwo sees the restored wolf",
            |c| count(c, 6829) == 1,
        )
        .await;
        two.pump(Duration::from_secs(2)).await;
        assert_eq!(count(&two, 6829), 1, "famtwo sees exactly one spirit wolf");
        eprintln!(
            "famone (round {round}): logged back in; the spirit wolf is at {:?}",
            nearest_npcs(&one, &[6829]).first()
        );
    }

    // Dismiss now.
    one.send(if_button(196, 662, 53, -1)).await;
    one.until_pinging(Duration::from_secs(10), "the spirit wolf dismissed", |c| {
        nearest_npcs(c, &[6829]).is_empty() && varp(c, 448) == Some(-1)
    })
    .await;
    two.until_pinging(Duration::from_secs(10), "famtwo no longer sees it", |c| {
        count(c, 6829) == 0
    })
    .await;
    eprintln!("famone: dismissed the spirit wolf");

    // The Thorny snail (a beast of burden): withdraw-all from the tab.
    let slot = one.slot_of(93, 12019).expect("the snail pouch");
    one.send(item_option4(12019, slot)).await;
    one.until_pinging(Duration::from_secs(15), "the thorny snail summoned", |c| {
        c.slot_of(93, 12019).is_none() && near(c, &[6806], 3)
    })
    .await;
    let from = one.messages.len();
    one.send(if_button(155, 662, 67, -1)).await;
    one.until_pinging(Duration::from_secs(10), "the empty beast of burden", |c| {
        said(c, from, "Your familiar is not carrying any items.")
    })
    .await;
    // The tab's special move (any other button): no scroll held.
    let from = one.messages.len();
    one.send(if_button(155, 662, 65, -1)).await;
    one.until_pinging(
        Duration::from_secs(10),
        "the special without a scroll",
        |c| {
            said(
                c,
                from,
                "You do not have enough scrolls left to do this special move.",
            )
        },
    )
    .await;
    // "Store": the beast of burden interface.
    let (snail, _) = nearest_npcs(&one, &[6806])[0];
    let opened = one.opened.len();
    one.send(npc_option3(snail as i32)).await;
    one.until_pinging(
        Duration::from_secs(15),
        "the beast of burden interface",
        |c| c.opened[opened..].iter().any(|(_, id)| *id == 671) && c.containers.contains_key(&30),
    )
    .await;
    let held = |c: &Client, container: i32, id: i32| -> i32 {
        c.containers
            .get(&container)
            .map(|slots| {
                slots
                    .values()
                    .filter(|(item, _)| *item == id)
                    .map(|(_, amount)| *amount)
                    .sum()
            })
            .unwrap_or(0)
    };
    // Store-1 (155 on 665:0) of a log.
    let log = one.slot_of(93, 1511).expect("a log");
    one.send(if_button(155, 665, 0, log)).await;
    one.until_pinging(Duration::from_secs(10), "a log stored", |c| {
        held(c, 30, 1511) == 1 && held(c, 93, 1511) == 1
    })
    .await;
    // Store-X (234) of the coins, 40.
    let coins = one.slot_of(93, 995).expect("the coins");
    one.send(if_button(234, 665, 0, coins)).await;
    one.pump(Duration::from_secs(1)).await;
    one.send(frame(23, &[&40i32.to_be_bytes()])).await;
    one.until_pinging(Duration::from_secs(10), "40 coins stored", |c| {
        held(c, 30, 995) == 40 && held(c, 93, 995) == 60
    })
    .await;
    // Withdraw-1 (155 on 671:27) of the log, then Withdraw-all (671:29).
    let stored = one.containers[&30]
        .iter()
        .find(|(_, (id, _))| *id == 1511)
        .map(|(slot, _)| *slot)
        .expect("the stored log");
    one.send(if_button(155, 671, 27, stored)).await;
    one.until_pinging(Duration::from_secs(10), "the log withdrawn", |c| {
        held(c, 30, 1511) == 0 && held(c, 93, 1511) == 2
    })
    .await;
    one.send(if_button(155, 671, 29, 0)).await;
    one.until_pinging(Duration::from_secs(10), "everything withdrawn", |c| {
        held(c, 30, 995) == 0 && held(c, 93, 995) == 100
    })
    .await;
    eprintln!("famone: stored a log and 40 coins in the thorny snail and withdrew them");
    one.send(if_button(196, 662, 53, -1)).await;
    one.until_pinging(Duration::from_secs(10), "the thorny snail dismissed", |c| {
        nearest_npcs(c, &[6806]).is_empty() && varp(c, 448) == Some(-1)
    })
    .await;
    eprintln!("famone: summoned the thorny snail, withdrew nothing, dismissed it");

    // The kitten: drop it to summon it; it grows; the save keeps it.
    let slot = one.slot_of(93, 1555).expect("the kitten in the inventory");
    one.send(item_option5(1555, slot)).await;
    one.until_pinging(Duration::from_secs(15), "the kitten summoned", |c| {
        c.slot_of(93, 1555).is_none() && !nearest_npcs(c, &[761]).is_empty()
    })
    .await;
    one.pump(Duration::from_secs(4)).await;
    let earlier = save_stamp(&players, "famone");
    one.writer.close(1000, "logout").await.unwrap();
    let save = logout_save(
        &players,
        "famone",
        earlier,
        "the kitten",
        Some(&mut two),
        |s| s["familiarManager"]["currentPet"] == "1555",
    )
    .await;
    let manager = &save["familiarManager"];
    assert_eq!(manager["currentPet"], "1555", "the saved pet: {manager}");
    let details = manager["petDetails"]["1555"][0].clone();
    let growth: f64 = details["growth"].as_str().unwrap().parse().unwrap();
    let hunger: f64 = details["hunger"].as_str().unwrap().parse().unwrap();
    assert!(growth > 0.0, "the kitten grew: {details}");
    assert!(hunger > 0.0, "the kitten got hungry: {details}");
    eprintln!("famone: the kitten's details after a few ticks {details}");
    one = enter(address, "famone").await;
    one.until_pinging(Duration::from_secs(15), "the kitten restored", |c| {
        near(c, &[761], 3)
    })
    .await;
    let (kitten, at) = nearest_npcs(&one, &[761])[0];
    eprintln!("famone: the kitten restored: NPC 761 (index {kitten}) at {at:?}");
    // FamiliarFeedPlugin: bones are a pet food (a dog's), not the kitten's.
    let from = one.messages.len();
    let slot = one.slot_of(93, 526).expect("the bones");
    one.send(use_with_npc(526, slot, kitten as i32)).await;
    one.until_pinging(Duration::from_secs(15), "the kitten refuses bones", |c| {
        c.messages[from..]
            .iter()
            .any(|(_, m)| m == "Nothing interesting happens.")
    })
    .await;
    assert!(one.slot_of(93, 526).is_some(), "the bones are kept");
    let from = one.messages.len();
    let slot = one.slot_of(93, 317).expect("the raw shrimps");
    one.send(use_with_npc(317, slot, kitten as i32)).await;
    one.until_pinging(Duration::from_secs(15), "the kitten fed", |c| {
        c.slot_of(93, 317).is_none()
            && c.messages[from..]
                .iter()
                .any(|(_, m)| m == "Your pet happily eats the Raw shrimps.")
    })
    .await;
    eprintln!("famone: the kitten refused bones and ate the raw shrimps");
    one.send(npc_option1(kitten as i32)).await;
    one.until_pinging(Duration::from_secs(15), "the kitten picked up", |c| {
        c.slot_of(93, 1555).is_some() && nearest_npcs(c, &[761]).is_empty()
    })
    .await;
    eprintln!("famone: picked the kitten up again");
    one.writer.close(1000, "logout").await.unwrap();
    two.writer.close(1000, "logout").await.unwrap();

    // A save naming a familiar whose class is not installed (6873, a pack
    // yak): the login succeeds, the familiar is not spawned, and the next
    // save writes it back unchanged.
    let held = serde_json::json!({"originalId": "6873", "ticks": "300", "specialPoints": "45", "lifepoints": 20});
    write_save_with(&players, "traceone", "famthree", start, &[], |save| {
        save["familiarManager"] = serde_json::json!({"petDetails": {}, "familiar": held.clone()});
    });
    let mut three = enter(address, "famthree").await;
    three.pump(Duration::from_secs(3)).await;
    assert!(
        nearest_npcs(&three, &[6873, 6874]).is_empty(),
        "no pack yak is spawned"
    );
    let earlier = save_stamp(&players, "famthree");
    three.writer.close(1000, "logout").await.unwrap();
    // The save written by the test already names the yak: wait for the
    // logout's own.
    let save = logout_save(&players, "famthree", earlier, "a save", None, |_| true).await;
    assert_eq!(
        save["familiarManager"]["familiar"], held,
        "the held familiar written back"
    );
    eprintln!(
        "famthree: logged in and out with an uninstalled familiar held: {}",
        save["familiarManager"]
    );
}

/// `StringUtils.stringToLong` for a lower-case name.
fn name37(name: &str) -> i64 {
    name.bytes().fold(0i64, |value, c| {
        value * 37
            + match c {
                b'a'..=b'z' => i64::from(c - b'a') + 1,
                b'0'..=b'9' => i64::from(c - b'0') + 27,
                _ => 0,
            }
    })
}

/// The Appearance flag written by the original's flag writer over the live
/// receivers (world::live::appearance): `lookone` is saved as a female
/// character with body colours and 40 Attack, Strength and Defence, holding
/// a bronze two-handed sword (1307). A second character reads its block:
/// gender, the saved looks and colours, the name, the combat level of the
/// saved skills and the default render animation; after `lookone` wields
/// the sword, the weapon slot and the sword's render animation (124, from
/// `Appearance.setAnimations`).
async fn appearance_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let looks = [45, 1000, 56, 61, 68, 70, 79];
    let colours = [5, 0, 3, 0, 4, 7, 2];
    write_save_with(
        &players,
        "traceone",
        "lookone",
        [3230, 3230, 0],
        &[(0, 1307, 1)],
        |save| {
            save["appearance"]["gender"] = Value::String("1".into());
            save["appearance"]["appearance_cache"] = Value::Array(
                looks
                    .iter()
                    .zip(colours)
                    .map(|(look, colour)| {
                        serde_json::json!({"look": look.to_string(), "color": colour.to_string()})
                    })
                    .collect(),
            );
            for row in save["skills"].as_array_mut().expect("skill rows") {
                if matches!(row["id"].as_str(), Some("0" | "1" | "2")) {
                    row["static"] = Value::String("40".into());
                    row["dynamic"] = Value::String("40".into());
                    row["experience"] = Value::String("37224.0".into());
                }
            }
        },
    );
    write_save(&players, "traceone", "looktwo", [3231, 3230, 0], &[]);
    let mut one = enter(address, "lookone").await;
    let mut two = enter(address, "looktwo").await;
    let index_one = one.index;
    two.until(Duration::from_secs(10), "lookone's appearance", |c| {
        c.appearance_of(index_one).is_some()
    })
    .await;
    let seen = two.appearance_of(index_one).unwrap().clone();
    assert_eq!(seen.flags & 1, 1, "lookone is female: {seen:?}");
    assert_eq!(
        seen.flags & !1,
        0,
        "size 1 outside the wilderness: {seen:?}"
    );
    assert_eq!((seen.skull_icon, seen.prayer_icon), (-1, -1), "{seen:?}");
    // prepareBodyData of a naked character: chest, arms, legs, hair, hands,
    // feet and the beard part from the saved looks (0x100 + look).
    assert_eq!(
        seen.slots,
        [
            0,
            0,
            0,
            0,
            looks[2] + 0x100,
            0,
            looks[3] + 0x100,
            looks[5] + 0x100,
            looks[0] + 0x100,
            looks[4] + 0x100,
            looks[6] + 0x100,
            looks[1] + 0x100
        ],
        "{seen:?}"
    );
    // Hair, torso, legs, feet and skin colours.
    assert_eq!(seen.colors, [5, 3, 7, 2, 4], "{seen:?}");
    assert_eq!(seen.bas, 1426, "the default render animation: {seen:?}");
    assert_eq!(seen.name37, name37("lookone"), "{seen:?}");
    // 0.25 * (40 Defence + 10 Hitpoints) + 0.325 * (40 Attack + 40 Strength).
    assert_eq!(
        (seen.combat, seen.combat_with_summoning, seen.combat_range),
        (38, 38, -1),
        "{seen:?}"
    );
    // lookone's own block is the same field.
    one.until(Duration::from_secs(10), "its own appearance", |c| {
        c.appearance_of(players::SELF as i32).is_some()
    })
    .await;
    assert_eq!(one.appearance_of(players::SELF as i32), Some(&seen));
    eprintln!("looktwo reads lookone's saved gender, looks, colours, name and combat level 38");

    one.send(item_option2(1307, 0)).await;
    two.until(
        Duration::from_secs(10),
        "lookone's appearance with the two-handed sword",
        |c| {
            c.appearance_of(index_one)
                .is_some_and(|a| a.slots[3] >= 0x8000)
        },
    )
    .await;
    let armed = two.appearance_of(index_one).unwrap().clone();
    assert_eq!(armed.bas, 124, "the sword's render animation: {armed:?}");
    // A two-handed weapon leaves the shield slot empty; the body is unchanged.
    assert_eq!(armed.slots[5], 0, "{armed:?}");
    assert_eq!(armed.slots[4], seen.slots[4], "{armed:?}");
    assert_eq!(armed.colors, seen.colors, "{armed:?}");
    eprintln!("looktwo sees lookone wield 1307: weapon slot worn, render animation 124");
    one.writer.close(1000, "logout").await.unwrap();
    two.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// Reconnect (login operation 18): `reconone` walks, then its connection
/// drops. The original answers a reconnect AlreadyOnline while the old
/// player is still in the repository (`Login.kt` reads
/// `Repository.getPlayerByName`), so the client retries; once the
/// disconnection queue has saved and removed the old player the reconnect
/// is admitted: `LoginParser.reconnect` with `Player.initReconnect` runs in
/// place of `Player.init`, and the character is back where it stood, sees
/// itself and walks. `recontwo` stays online and sees `reconone` return.
async fn reconnect_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_save(&players, "traceone", "reconone", [3236, 3222, 0], &[]);
    write_save(&players, "traceone", "recontwo", [3236, 3224, 0], &[]);
    let mut one = enter(address, "reconone").await;
    let mut two = enter(address, "recontwo").await;
    let old_index = one.index;
    two.until(Duration::from_secs(10), "reconone in view", |c| {
        c.players.players[old_index as usize].is_some()
    })
    .await;
    let stood = [3238, 3222, 0];
    one.send(actions::worldspace_walk(stood[0], stood[1], false))
        .await;
    one.until(Duration::from_secs(10), "reconone's walk", |c| {
        c.position() == stood
    })
    .await;
    // The connection is lost: no logout, the socket just goes.
    drop(one);
    let started = Instant::now();
    let mut refused = 0;
    let mut one = loop {
        let (code, client) = Client::login_as(address, "reconone", true).await;
        match (code, client) {
            (2, Some(client)) => break client,
            // AlreadyOnline: the old player has not left the repository yet.
            (5, None) => refused += 1,
            (other, _) => panic!("reconone's reconnect was answered {other}"),
        }
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "reconone's reconnect was refused {refused} times"
        );
        two.pump(Duration::from_millis(300)).await;
    };
    eprintln!(
        "reconone's reconnect was admitted after {} ms ({refused} AlreadyOnline replies)",
        started.elapsed().as_millis()
    );
    one.until(Duration::from_secs(10), "the reconnect's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    assert_eq!(one.position(), stood, "reconone is back where it stood");
    let index = one.index;
    one.until(Duration::from_secs(10), "its own appearance", |c| {
        c.appearance_of(players::SELF as i32).is_some()
    })
    .await;
    assert_eq!(
        one.appearance_of(players::SELF as i32).unwrap().name37,
        name37("reconone"),
        "reconone's own appearance block"
    );
    // The player who stayed sees reconone again, with its appearance, after
    // the reconnect (updates received before it do not count).
    let from = two.updates.len();
    two.until(Duration::from_secs(10), "reconone back in view", |c| {
        c.players.players[index as usize].is_some()
            && c.updates[from.min(c.updates.len())..].iter().any(|(_, u)| {
                u.extended.iter().any(|e| {
                    e.index == index as usize
                        && e.fields.iter().any(|f| {
                            matches!(f, players::Field::Appearance { appearance, .. }
                                if appearance.name37 == name37("reconone"))
                        })
                })
            })
    })
    .await;
    // The reconnected character plays on: it walks and both see it.
    let target = [3238, 3225, 0];
    one.send(actions::worldspace_walk(target[0], target[1], false))
        .await;
    one.until(
        Duration::from_secs(10),
        "reconone's walk after reconnect",
        |c| c.position() == target,
    )
    .await;
    eprintln!("reconone reconnected at {stood:?}, saw itself and walked to {target:?}");
    one.writer.close(1000, "logout").await.unwrap();
    two.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// Copies a directory tree (the world template's data for a world with a
/// changed configuration).
fn copy_tree(from: &std::path::Path, to: &std::path::Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).unwrap();
        }
    }
}

/// The bank PIN outside development mode: `BankContainer.open` skips the PIN
/// only when `isDevMode()`, and the shared test world has `dev = true`, so
/// this test boots its own world from a copy of the template with
/// `dev = false`. A new character (`pinbase`) logs in and out for a save; a
/// copy of it with an active PIN (`pinlock`) uses Draynor's booth: the
/// interaction script reaches the booth and `openBankAccount` asks for the
/// PIN entry interface (`BankPinManager.openType(1)`), a named refusal in
/// the live world, so the bank (762) does not open. A copy without a PIN
/// (`pinfree`) then gets the bank at the same booth.
#[test]
fn live_world_bank_booth_refuses_a_pin_holder_outside_development_mode() {
    let Some((cache, template)) = inputs() else {
        eprintln!(
            "SKIPPED: the live world needs assets/cache and runs/startup-loaders-oracle/template (or RS09_CACHE / RS09_STARTUP_WORLD)"
        );
        return;
    };
    let root = std::env::temp_dir().join(format!("rs09-live-pin-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let data = root.join("template");
    copy_tree(&template.join("data"), &data.join("data"));
    let conf = std::fs::read_to_string(template.join("worldprops/default.conf")).unwrap();
    assert!(
        conf.lines().any(|l| l.trim() == "dev = true"),
        "the template's configuration has dev = true"
    );
    let conf: String = conf
        .lines()
        .map(|l| {
            if l.trim() == "dev = true" {
                "dev = false"
            } else {
                l
            }
        })
        .map(|l| format!("{l}\n"))
        .collect();
    std::fs::create_dir_all(data.join("worldprops")).unwrap();
    std::fs::write(data.join("worldprops/default.conf"), conf).unwrap();
    let saves = root.join("saves");
    let running = server::start(Options {
        data,
        cache: cache.clone(),
        saves: saves.clone(),
        verbose: std::env::var_os("RS09_LIVE_VERBOSE").is_some(),
        event_probe: Vec::new(),
        content_probe: None,
        quest_probe: false,
    })
    .expect("the live world boots with dev = false");
    let limits = rs09_cache::Limits::default();
    let catalog = Arc::new(
        rs09_server::catalog::Catalog::new(
            rs09_cache::store::Store::open(
                &cache,
                rs09_cache::store::StorageMode::Resident,
                limits,
            )
            .unwrap(),
            limits,
            1024,
            16 * 1024 * 1024,
        )
        .unwrap(),
    );
    let tokio = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .enable_all()
        .build()
        .unwrap();
    let service = Service::new(
        catalog,
        Config {
            authenticator: Some(running.authenticator.clone()),
            world: Some(running.gate.clone()),
            ..Config::default()
        },
        530,
    )
    .unwrap();
    tokio.block_on(async {
        let server = service
            .start("127.0.0.1:0".parse().unwrap(), None)
            .await
            .unwrap();
        let address = server.tcp;
        let players = saves.join("players");
        // A new character for a save to copy.
        let (code, base) = Client::login(address, "pinbase").await;
        assert_eq!(code, 2, "pinbase's login");
        let mut base = base.unwrap();
        base.until(Duration::from_secs(10), "pinbase's rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
        base.writer.close(1000, "logout").await.unwrap();
        let end = Instant::now() + Duration::from_secs(15);
        while !players.join("pinbase.json").exists() {
            assert!(Instant::now() < end, "pinbase's save was not written");
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
        write_save_with(&players, "pinbase", "pinlock", [3093, 3243, 0], &[], |save| {
            save["bankPinManager"] =
                serde_json::json!({"pin": "1234", "longRecovery": false, "status": "2"});
        });
        let (code, one) = Client::login(address, "pinlock").await;
        assert_eq!(code, 2, "pinlock's login");
        let mut one = one.unwrap();
        one.until(Duration::from_secs(10), "pinlock's rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
        let opened = one.opened.len();
        one.send(scenery_option2(2213, 3091, 3243)).await;
        one.until(Duration::from_secs(15), "pinlock at the booth", |c| {
            let at = c.position();
            (at[0] - 3091).abs() + (at[1] - 3243).abs() == 1
        })
        .await;
        one.pump(Duration::from_secs(3)).await;
        assert!(
            !one.opened[opened..].iter().any(|(_, id)| *id == 762),
            "the bank opened for a PIN holder with dev = false"
        );
        eprintln!(
            "pinlock: reached the booth with an active PIN and dev = false; the bank stayed shut (the PIN entry interface is refused)"
        );
        one.writer.close(1000, "logout").await.unwrap();
        // The control: without a PIN, the same booth in the same world opens
        // the bank, so the refusal above is the PIN's.
        write_save(&players, "pinbase", "pinfree", [3093, 3243, 0], &[]);
        let (code, two) = Client::login(address, "pinfree").await;
        assert_eq!(code, 2, "pinfree's login");
        let mut two = two.unwrap();
        two.until(Duration::from_secs(10), "pinfree's rebuild", |c| {
            c.base.is_some() && !c.updates.is_empty()
        })
        .await;
        let opened = two.opened.len();
        two.send(scenery_option2(2213, 3091, 3243)).await;
        two.until(Duration::from_secs(15), "the bank without a PIN", |c| {
            c.opened[opened..].iter().any(|(_, id)| *id == 762)
        })
        .await;
        eprintln!("pinfree: no PIN, dev = false: the booth opened the bank");
        two.writer.close(1000, "logout").await.unwrap();
        tokio::time::sleep(Duration::from_secs(2)).await;
        server.shutdown().await.unwrap();
    });
    running.stop();
    let _ = std::fs::remove_dir_all(&root);
}

/// Doors (DoorManagingPlugin over the live scene, super::doors): `doorone`,
/// saved in Lumbridge castle's kitchen south of its north door (12348 at
/// 3207,3217, a wall on the tile's north side), uses Open (254). The walk
/// to `DoorActionHandler.getDestination`'s tile, the delayed arrival,
/// `DoorActionHandler.handle`: sound 62, the door replaced by its open form
/// (10327 at 3207,3218, the 500-tick restoration submitted) and the
/// collision changed, so `doorone` walks through to the tile north of the
/// door. `doortwo`, standing north of the kitchen, sees the change in its
/// chunk updates (195 then 179). `doorone` then uses Close on the open door:
/// the constructed door's replaced original comes back (sound 60), and
/// `doortwo` sees 12348 at 3207,3217 again.
async fn door_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    const DOOR: i32 = 12348;
    const OPEN: i32 = 10327;
    let at = [3207, 3217, 0];
    let opened_at = [3207, 3218, 0];
    let players = saves.join("players");
    write_save(&players, "traceone", "doorone", [3207, 3216, 0], &[]);
    write_save(&players, "traceone", "doortwo", [3210, 3221, 0], &[]);
    let mut one = enter(address, "doorone").await;
    let mut two = enter(address, "doortwo").await;
    assert_eq!(one.position(), [3207, 3216, 0], "doorone's saved location");
    let (one_from, two_from) = (one.loc_changes.len(), two.loc_changes.len());
    let frames_from = one.frames.len();
    one.send(scenery_option1(DOOR, at[0], at[1])).await;
    let saw_open = |c: &Client, from: usize| {
        c.loc_changes[from..]
            .iter()
            .any(|(_, tile, id)| *tile == opened_at && *id == Some(OPEN))
    };
    one.until(Duration::from_secs(10), "the open door", |c| {
        saw_open(c, one_from)
    })
    .await;
    two.until(Duration::from_secs(5), "doortwo sees the open door", |c| {
        saw_open(c, two_from)
    })
    .await;
    assert!(
        two.loc_changes[two_from..]
            .iter()
            .any(|(_, tile, id)| *tile == at && id.is_none()),
        "doortwo sees the closed door removed: {:?}",
        &two.loc_changes[two_from..]
    );
    let sounds: Vec<i32> = one.frames[frames_from..]
        .iter()
        .filter_map(|f| match updates::ServerUpdate::decode(f) {
            Ok(Some(updates::ServerUpdate::SynthSound { id, .. })) => Some(id),
            _ => None,
        })
        .collect();
    assert!(sounds.contains(&62), "the door's open sound 62: {sounds:?}");
    eprintln!(
        "doorone opened door {DOOR} at {at:?} from {:?}: {OPEN} at {opened_at:?}; doortwo saw {:?}",
        one.position(),
        &two.loc_changes[two_from..]
    );
    // Through the doorway: north of the door, where the closed door's wall
    // stood between the tiles.
    let through = [3207, 3219, 0];
    assert_eq!(one.position(), at, "doorone on the door's tile");
    one.send(actions::worldspace_walk(through[0], through[1], false))
        .await;
    let steps = track_walk(&mut one, Duration::from_secs(10), through).await;
    assert_eq!(
        steps,
        [at, opened_at, through],
        "doorone's steps go straight through the doorway"
    );
    eprintln!("doorone walked through the doorway: {steps:?}");

    // Close: the constructed open door's replaced original comes back.
    let (one_from, two_from) = (one.loc_changes.len(), two.loc_changes.len());
    let frames_from = one.frames.len();
    one.send(scenery_option1(OPEN, opened_at[0], opened_at[1]))
        .await;
    let saw_closed = |c: &Client, from: usize| {
        c.loc_changes[from..]
            .iter()
            .any(|(_, tile, id)| *tile == at && *id == Some(DOOR))
    };
    one.until(Duration::from_secs(10), "the closed door", |c| {
        saw_closed(c, one_from)
    })
    .await;
    two.until(
        Duration::from_secs(5),
        "doortwo sees the door closed",
        |c| saw_closed(c, two_from),
    )
    .await;
    let sounds: Vec<i32> = one.frames[frames_from..]
        .iter()
        .filter_map(|f| match updates::ServerUpdate::decode(f) {
            Ok(Some(updates::ServerUpdate::SynthSound { id, .. })) => Some(id),
            _ => None,
        })
        .collect();
    assert!(
        sounds.contains(&60),
        "the door's close sound 60: {sounds:?}"
    );
    eprintln!(
        "doorone closed the door: doortwo saw {:?}",
        &two.loc_changes[two_from..]
    );
    // The wall is back: a walk to the kitchen tile south of the door never
    // steps through the door's tiles (it goes round, or stops).
    let kitchen = [3207, 3216, 0];
    one.send(actions::worldspace_walk(kitchen[0], kitchen[1], false))
        .await;
    let steps = track_walk(&mut one, Duration::from_secs(8), kitchen).await;
    assert!(
        !steps.windows(2).any(|w| w[0] == opened_at && w[1] == at),
        "the walk back went through the closed door: {steps:?}"
    );
    assert!(
        steps.len() > 4 || steps.last() != Some(&kitchen),
        "the walk back did not go round the closed door: {steps:?}"
    );
    eprintln!("doorone's walk back after the close: {steps:?}");
    one.writer.close(1000, "logout").await.unwrap();
    two.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // The castle's entrance: the large double door (12349 at 3213,3221 and
    // 12350 at 3213,3222, walls on the tiles' west sides). `bigone` opens it
    // from the courtyard: both leaves are replaced by their open form 11382
    // one tile west (`DoorActionHandler.open` with the second door), the
    // player walks into the castle, then closes it: both leaves come back.
    write_save(&players, "traceone", "bigone", [3215, 3221, 0], &[]);
    write_save(&players, "traceone", "bigtwo", [3217, 3225, 0], &[]);
    let mut one = enter(address, "bigone").await;
    let mut two = enter(address, "bigtwo").await;
    let leaves = [([3213, 3221, 0], 12349), ([3213, 3222, 0], 12350)];
    let open_leaves = [[3212, 3221, 0], [3212, 3222, 0]];
    let (one_from, two_from) = (one.loc_changes.len(), two.loc_changes.len());
    one.send(scenery_option1(12349, 3213, 3221)).await;
    let opened = |c: &Client, from: usize| {
        open_leaves.iter().all(|tile| {
            c.loc_changes[from..]
                .iter()
                .any(|(_, t, id)| t == tile && *id == Some(11382))
        }) && leaves.iter().all(|(tile, _)| {
            c.loc_changes[from..]
                .iter()
                .any(|(_, t, id)| t == tile && id.is_none())
        })
    };
    one.until(Duration::from_secs(10), "the open double door", |c| {
        opened(c, one_from)
    })
    .await;
    two.until(
        Duration::from_secs(5),
        "bigtwo sees the double door open",
        |c| opened(c, two_from),
    )
    .await;
    let inside = [3211, 3221, 0];
    one.send(actions::worldspace_walk(inside[0], inside[1], false))
        .await;
    one.until(Duration::from_secs(10), "bigone inside the castle", |c| {
        c.position() == inside
    })
    .await;
    eprintln!(
        "bigone opened the castle's double door and walked in to {inside:?}; bigtwo saw {:?}",
        &two.loc_changes[two_from..]
    );
    let (one_from, two_from) = (one.loc_changes.len(), two.loc_changes.len());
    one.send(scenery_option1(11382, 3212, 3221)).await;
    let closed = |c: &Client, from: usize| {
        leaves.iter().all(|(tile, id)| {
            c.loc_changes[from..]
                .iter()
                .any(|(_, t, i)| t == tile && *i == Some(*id))
        })
    };
    one.until(Duration::from_secs(10), "the double door closed", |c| {
        closed(c, one_from)
    })
    .await;
    two.until(Duration::from_secs(5), "bigtwo sees it closed", |c| {
        closed(c, two_from)
    })
    .await;
    eprintln!(
        "bigone closed the double door: bigtwo saw {:?}",
        &two.loc_changes[two_from..]
    );
    one.writer.close(1000, "logout").await.unwrap();
    two.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // A door the map holds open (36848 at 3233,3203, whose option is
    // Close): DoorActionHandler.handle's close branch with the door
    // configuration's row for 36848 (DoorConfigLoader's reverse entry): the
    // open sound, then the closed form 36847 one tile east, permanently.
    write_save(&players, "traceone", "shutone", [3233, 3203, 0], &[]);
    let mut one = enter(address, "shutone").await;
    let (from, frames_from) = (one.loc_changes.len(), one.frames.len());
    one.send(scenery_option1(36848, 3233, 3203)).await;
    one.until(Duration::from_secs(10), "the map's open door closed", |c| {
        c.loc_changes[from..]
            .iter()
            .any(|(_, t, id)| *t == [3234, 3203, 0] && *id == Some(36847))
            && c.loc_changes[from..]
                .iter()
                .any(|(_, t, id)| *t == [3233, 3203, 0] && id.is_none())
    })
    .await;
    let sounds: Vec<i32> = one.frames[frames_from..]
        .iter()
        .filter_map(|f| match updates::ServerUpdate::decode(f) {
            Ok(Some(updates::ServerUpdate::SynthSound { id, .. })) => Some(id),
            _ => None,
        })
        .collect();
    assert_eq!(sounds, [62], "the close branch's sound");
    eprintln!(
        "shutone closed the map's open door 36848: {:?}",
        &one.loc_changes[from..]
    );
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // Content that claims a door before DoorManagingPlugin is not ported
    // (`world::door_claims`, from the booted original). The Al Kharid toll
    // gate's Open is TollGateOptionPlugin's handler on the gate's
    // definition: InteractPlugin walks `tollone` (three tiles west) to the
    // gate as the original does for that handler, then the handler step is
    // refused by name: the gate does not change and no message comes ("the
    // door handler would open it; a handler answering false would say
    // "Nothing interesting happens.").
    let start = [3265, 3227, 0];
    write_save(&players, "traceone", "tollone", start, &[]);
    let mut one = enter(address, "tollone").await;
    let (from, messages_from) = (one.loc_changes.len(), one.messages.len());
    one.send(scenery_option1(35549, 3268, 3227)).await;
    one.pump(Duration::from_secs(5)).await;
    assert!(
        one.loc_changes[from..].is_empty(),
        "the toll gate did not open: {:?}",
        &one.loc_changes[from..]
    );
    assert!(
        one.messages[messages_from..].is_empty(),
        "no message for a refused click: {:?}",
        &one.messages[messages_from..]
    );
    eprintln!(
        "tollone: the toll gate's Open is refused (TollGateOptionPlugin not ported); tollone at {:?}",
        one.position()
    );
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // A PluginInteractionManager OBJECT plugin is asked before the option
    // handler and its walk: the Fishing Contest gate (47 at 2642,3442,
    // GateInteraction) is refused at that step, so `gateone`, three tiles
    // east, does not move and the gate does not change.
    let start = [2645, 3442, 0];
    write_save(&players, "traceone", "gateone", start, &[]);
    let mut one = enter(address, "gateone").await;
    let (from, messages_from) = (one.loc_changes.len(), one.messages.len());
    one.send(scenery_option1(47, 2642, 3442)).await;
    one.pump(Duration::from_secs(5)).await;
    assert!(
        one.loc_changes[from..].is_empty(),
        "the Fishing Contest gate did not open: {:?}",
        &one.loc_changes[from..]
    );
    assert_eq!(one.position(), start, "gateone did not walk to the gate");
    assert!(
        one.messages[messages_from..].is_empty(),
        "no message for a refused click: {:?}",
        &one.messages[messages_from..]
    );
    eprintln!(
        "gateone: the Fishing Contest gate is refused before any walk (GateInteraction not ported)"
    );
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// A door's restoration: `restoreone` opens the castle's north-east door
/// (36846 at 3230,3235, a wall on the tile's north side; away from the
/// other scenarios' players, whom it would otherwise stand beside for five
/// minutes) and waits: the open form is a temporary replacement whose restoration pulse
/// (`SceneryBuilder.replace(..., 500)`) runs on GameWorld.Pulser (the
/// driver's runner). About 500 ticks later the
/// closed door is back in the client's chunk updates. It runs beside the
/// other scenarios and sends PING (93) while it waits.
async fn door_restore_scenario(address: std::net::SocketAddr, saves: PathBuf) {
    let players = saves.join("players");
    write_save(&players, "traceone", "restoreone", [3230, 3234, 0], &[]);
    let mut one = enter(address, "restoreone").await;
    let from = one.loc_changes.len();
    one.send(scenery_option1(36846, 3230, 3235)).await;
    one.until(Duration::from_secs(10), "the north-east door opened", |c| {
        c.loc_changes[from..]
            .iter()
            .any(|(_, t, id)| *t == [3230, 3235, 0] && id.is_none())
    })
    .await;
    let opened = Instant::now();
    // The open form one tile north (rotation 1's point), as 36848.
    let open_at = [3230, 3236, 0];
    assert!(
        one.loc_changes
            .iter()
            .any(|(_, t, id)| *t == open_at && *id == Some(36848)),
        "the open form at {open_at:?}: {:?}",
        &one.loc_changes[from..]
    );
    let from = one.loc_changes.len();
    let restored = |c: &Client, from: usize| {
        c.loc_changes[from..]
            .iter()
            .any(|(_, t, id)| *t == [3230, 3235, 0] && *id == Some(36846))
            && c.loc_changes[from..]
                .iter()
                .any(|(_, t, id)| *t == open_at && id.is_none())
    };
    // A second viewer arrives while the door is open: the chunk's
    // synchronisation shows it the open door, then the restoration.
    one.until_pinging(Duration::from_secs(270), "the door still open", |_| {
        opened.elapsed() >= Duration::from_secs(260)
    })
    .await;
    assert!(!restored(&one, from), "restored before 260 s");
    write_save(&players, "traceone", "restoretwo", [3231, 3236, 0], &[]);
    let mut two = enter(address, "restoretwo").await;
    assert!(
        two.loc_changes
            .iter()
            .any(|(_, t, id)| *t == open_at && *id == Some(36848)),
        "restoretwo sees the open door on arrival: {:?}",
        two.loc_changes
    );
    let two_from = two.loc_changes.len();
    // Both clients read and PING (93) while they wait.
    let end = Instant::now() + Duration::from_secs(80);
    let mut ping = Instant::now();
    while !restored(&one, from) {
        assert!(
            Instant::now() < end && !one.closed && !two.closed,
            "restoreone: timed out waiting for the north-east door restored"
        );
        if ping.elapsed() > Duration::from_secs(5) {
            one.send(frame(93, &[])).await;
            two.send(frame(93, &[])).await;
            ping = Instant::now();
        }
        one.pump(Duration::from_millis(100)).await;
        two.pump(Duration::from_millis(100)).await;
    }
    let after = opened.elapsed().as_secs_f64();
    // 500 ticks of 600 ms, from the tick the door opened.
    assert!(
        (285.0..=330.0).contains(&after),
        "the restoration after {after:.1} s, not about 500 ticks"
    );
    two.until(
        Duration::from_secs(5),
        "restoretwo sees the restoration",
        |c| restored(c, two_from),
    )
    .await;
    eprintln!(
        "restoreone: the door 36846 came back after {after:.1} s, seen by both: {:?}",
        &one.loc_changes[from..]
    );
    one.writer.close(1000, "logout").await.unwrap();
    two.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// Reads until the client stands on `target` (or `limit` passes) and
/// returns each distinct tile it stood on, starting with the current one.
async fn track_walk(c: &mut Client, limit: Duration, target: [i32; 3]) -> Vec<[i32; 3]> {
    let end = Instant::now() + limit;
    let mut steps = vec![c.position()];
    while Instant::now() < end && c.position() != target {
        c.pump(Duration::from_millis(100)).await;
        let here = c.position();
        if steps.last() != Some(&here) {
            steps.push(here);
        }
    }
    steps
}

/// The Lumbridge combat tutors (world/content/lumbridge, docs/combat-tutors.md):
/// a tutor in view by its NPC id.
struct Tutor {
    id: i32,
}
impl Tutor {
    fn index(&self, c: &Client) -> Option<i32> {
        c.npcs
            .actors
            .iter()
            .find(|(_, n)| n.type_id == self.id)
            .map(|(i, _)| *i as i32)
    }
    async fn in_view(&self, one: &mut Client) -> i32 {
        one.until(Duration::from_secs(15), "the tutor in view", |c| {
            self.index(c).is_some()
        })
        .await;
        self.index(one).unwrap()
    }
}
/// The component pointer of the first text since `from` holding `what`.
fn tutor_text(c: &Client, from: usize, what: &str) -> Option<i32> {
    c.texts[from..]
        .iter()
        .find(|(_, _, t)| t.contains(what))
        .map(|(_, p, _)| *p)
}
/// Waits for `what` in a chatbox text since `from` and answers its chatbox.
async fn tutor_says(one: &mut Client, from: usize, what: &str) -> i32 {
    one.until(Duration::from_secs(15), what, |c| {
        tutor_text(c, from, what).is_some()
    })
    .await;
    tutor_text(one, from, what).unwrap() >> 16
}
/// Continue on the last chatbox, then waits for `what`; answers its chatbox.
async fn tutor_continue(one: &mut Client, what: &str) -> i32 {
    let last = one.texts.last().map_or(0, |(_, p, _)| *p);
    let from = one.texts.len();
    one.send(continue_option(last >> 16, 5)).await;
    tutor_says(one, from, what).await
}
/// Chooses the option whose text holds `option` on the open options chatbox,
/// then waits for `what`.
async fn tutor_choose(one: &mut Client, option: &str, what: &str) -> i32 {
    let pointer = one
        .texts
        .iter()
        .rev()
        .find(|(_, _, t)| t.contains(option))
        .map(|(_, p, _)| *p)
        .unwrap_or_else(|| panic!("no option {option:?}"));
    let from = one.texts.len();
    one.send(continue_option(pointer >> 16, pointer & 0xffff))
        .await;
    tutor_says(one, from, what).await
}
/// The amount of `id` in the client's inventory (container 93).
fn tutor_held(c: &Client, id: i32) -> i32 {
    c.containers.get(&93).map_or(0, |slots| {
        slots
            .values()
            .filter(|(i, _)| *i == id)
            .map(|(_, a)| a)
            .sum()
    })
}
/// The last Continue ends the dialogue: CloseInterface (149), nothing more said.
async fn tutor_ends(one: &mut Client) {
    let last = one.texts.last().map_or(0, |(_, p, _)| *p);
    let (frames, texts) = (one.frames.len(), one.texts.len());
    one.send(continue_option(last >> 16, 5)).await;
    one.pump(Duration::from_secs(2)).await;
    let after: Vec<i32> = one.frames[frames..]
        .iter()
        .map(|f| i32::from(f.opcode))
        .collect();
    assert!(
        after.contains(&149),
        "the end closes the chatbox: frames {after:?}"
    );
    assert_eq!(one.texts.len(), texts, "nothing is said after the end");
}
async fn tutor_login(address: std::net::SocketAddr, name: &str) -> Client {
    let (code, one) = Client::login(address, name).await;
    assert_eq!(code, 2, "{name}'s login");
    let mut one = one.unwrap();
    one.until(Duration::from_secs(10), "the rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty()
    })
    .await;
    one
}
async fn tutor_logout(mut one: Client) {
    one.send(close_interface()).await;
    one.pump(Duration::from_secs(1)).await;
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}
/// The tutors' Claim option: the slot of "Claim" in the cache definitions of
/// Nemarti (1861) and Mikasi (4707).
const CLAIM_SLOT: u8 = 2;
fn claim(index: i32) -> Frame {
    rs09_protocol::game::menu::npc_option(CLAIM_SLOT, index).unwrap()
}

/// Harlan (705, HarlanDialogue): Talk-to, "Can you tell me about different
/// weapon types I can use?", the four pages, "I'd like a training sword and
/// shield.": the training sword (9703) and then the training shield (9704)
/// into an empty inventory, one item message (241) each, and the end. Asked
/// again, Harlan finds both and refuses ("You already have them!").
async fn harlan_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_save(&players, "traceone", "harlanone", [3209, 3253, 0], &[]);
    let mut one = tutor_login(address, "harlanone").await;
    let harlan = Tutor { id: 705 };
    let index = harlan.in_view(&mut one).await;
    for round in 0..2 {
        let from = one.texts.len();
        one.send(npc_option1(index)).await;
        let chatbox = tutor_says(&mut one, from, "Please tell me about skillcapes.").await;
        assert_eq!(chatbox, 230, "three options are chatbox 230");
        let chatbox = tutor_choose(&mut one, "different weapon types", "use?").await;
        assert_eq!(chatbox, 65, "the player's two lines are chatbox 65");
        for (said, chatbox) in [
            ("stabbing type weapons", 244),
            ("for Defence and many forms of Attack.", 241),
            ("It depends a lot on how you want to fight.", 244),
            ("this rather good sword!", 241),
        ] {
            assert_eq!(tutor_continue(&mut one, said).await, chatbox, "{said:?}");
        }
        let ask = "I'd like a training sword and shield.";
        assert_eq!(
            tutor_continue(&mut one, ask).await,
            228,
            "two options are chatbox 228"
        );
        assert_eq!(
            tutor_choose(&mut one, ask, ask).await,
            64,
            "the player's line"
        );
        if round == 0 {
            let sword = "Harlan gives you a training sword.";
            assert_eq!(
                tutor_continue(&mut one, sword).await,
                241,
                "the sword's item message"
            );
            one.until(Duration::from_secs(10), "the training sword", |c| {
                tutor_held(c, 9703) == 1
            })
            .await;
            let shield = "Harlan gives you a training shield.";
            assert_eq!(
                tutor_continue(&mut one, shield).await,
                241,
                "the shield's item message"
            );
            one.until(Duration::from_secs(10), "the training shield", |c| {
                tutor_held(c, 9704) == 1
            })
            .await;
            tutor_ends(&mut one).await;
        } else {
            let chatbox = tutor_continue(&mut one, "You already have them!").await;
            assert_eq!(chatbox, 242, "the refusal's two lines");
            tutor_ends(&mut one).await;
            assert_eq!(tutor_held(&one, 9703), 1, "still one sword");
            assert_eq!(tutor_held(&one, 9704), 1, "still one shield");
        }
    }
    tutor_logout(one).await;
}

/// Nemarti (1861, RangedTutorDialogue) and the Claim option
/// (GameInstructorPlugin, `open(1861, npc, true)`): Talk-to shows the three
/// options; Claim gives the training shortbow (9705) with its item message,
/// Continue gives 25 training arrows (9706), the next Continue ends; a second
/// Claim inside the 30 minutes refuses ("cheeky people try to take both!").
/// A player already holding the bow is refused by name ("You have a training
/// bow in your inventory.").
async fn nemarti_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_save(&players, "traceone", "nemartione", [3209, 3255, 0], &[]);
    write_save(
        &players,
        "traceone",
        "nemartitwo",
        [3209, 3255, 0],
        &[(0, 9705, 1)],
    );
    let nemarti = Tutor { id: 1861 };
    let mut one = tutor_login(address, "nemartione").await;
    let index = nemarti.in_view(&mut one).await;
    let from = one.texts.len();
    one.send(npc_option1(index)).await;
    assert_eq!(
        tutor_says(&mut one, from, "What about fletching?").await,
        230
    );
    assert_eq!(tutor_choose(&mut one, "Goodbye.", "Goodbye.").await, 64);
    tutor_ends(&mut one).await;

    let from = one.texts.len();
    one.send(claim(index)).await;
    // One string wider than the line: wrapped onto 242 (241 in the
    // original, docs/dialogue-line-wrap.md).
    let bow = "Nemarti gives you a Training Shortbow. It can only be";
    assert_eq!(
        tutor_says(&mut one, from, bow).await,
        242,
        "the bow's item message"
    );
    one.until(Duration::from_secs(10), "the training bow", |c| {
        tutor_held(c, 9705) == 1
    })
    .await;
    let arrows = "Nemarti gives you 25 training arrows. They can only be";
    assert_eq!(
        tutor_continue(&mut one, arrows).await,
        242,
        "the arrows' item message"
    );
    one.until(Duration::from_secs(10), "25 training arrows", |c| {
        tutor_held(c, 9706) == 25
    })
    .await;
    tutor_ends(&mut one).await;
    // A second claim inside the half hour.
    let from = one.texts.len();
    one.send(claim(index)).await;
    let chatbox = tutor_says(&mut one, from, "cheeky people try to take both!").await;
    assert_eq!(chatbox, 244, "the cooldown's four lines");
    let chatbox = tutor_continue(&mut one, "either arrows OR runes, but not both.").await;
    assert_eq!(chatbox, 243);
    tutor_ends(&mut one).await;
    assert_eq!(tutor_held(&one, 9705), 1, "still one bow");
    assert_eq!(tutor_held(&one, 9706), 25, "still 25 arrows");
    tutor_logout(one).await;

    let mut two = tutor_login(address, "nemartitwo").await;
    let index = nemarti.in_view(&mut two).await;
    let from = two.texts.len();
    two.send(claim(index)).await;
    let refusal = "You have a training bow in your inventory.";
    assert_eq!(tutor_says(&mut two, from, refusal).await, 241);
    tutor_ends(&mut two).await;
    assert_eq!(tutor_held(&two, 9706), 0, "no arrows for a bow holder");
    tutor_logout(two).await;
}

/// Mikasi (4707, MagicTutorDialogue) and the Claim option: Talk-to shows the
/// three options; Claim scans the 16x16 tiles for dropped runes, then gives
/// 30 mind runes (558) and 30 air runes (556) with two game messages and no
/// dialogue; a second Claim inside the 30 minutes refuses. A player holding
/// mind runes hears "You have some mind runes already!" and the Continue
/// gives the 30 air runes alone.
async fn mikasi_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_save(&players, "traceone", "mikasione", [3211, 3253, 0], &[]);
    write_save(
        &players,
        "traceone",
        "mikasitwo",
        [3211, 3254, 0],
        &[(0, 558, 5)],
    );
    let mikasi = Tutor { id: 4707 };
    let mut one = tutor_login(address, "mikasione").await;
    let index = mikasi.in_view(&mut one).await;
    let from = one.texts.len();
    one.send(npc_option1(index)).await;
    let options = tutor_says(&mut one, from, "Teach me about making runes.").await;
    assert_eq!(options, 230);
    assert_eq!(tutor_choose(&mut one, "Goodbye.", "Goodbye.").await, 64);
    tutor_ends(&mut one).await;

    let gave = |c: &Client, what: &str| c.messages.iter().any(|(_, m)| m == what);
    one.send(claim(index)).await;
    one.until(Duration::from_secs(15), "the runes", |c| {
        tutor_held(c, 558) == 30 && tutor_held(c, 556) == 30
    })
    .await;
    assert!(gave(&one, "Mikasi gives you 30 mind runes."));
    assert!(gave(&one, "Mikasi gives you 30 air runes."));
    let from = one.texts.len();
    one.send(claim(index)).await;
    let chatbox = tutor_says(&mut one, from, "cheeky people try to take both!").await;
    assert_eq!(chatbox, 244, "the cooldown's four lines");
    tutor_continue(&mut one, "either arrows OR runes, but not both.").await;
    tutor_ends(&mut one).await;
    let held = (tutor_held(&one, 558), tutor_held(&one, 556));
    assert_eq!(held, (30, 30), "nothing more inside the half hour");
    tutor_logout(one).await;

    let mut two = tutor_login(address, "mikasitwo").await;
    let index = mikasi.in_view(&mut two).await;
    let from = two.texts.len();
    two.send(claim(index)).await;
    let held = tutor_says(&mut two, from, "You have some mind runes already!").await;
    assert_eq!(held, 241);
    let last = two.texts.last().map_or(0, |(_, p, _)| *p);
    let frames = two.frames.len();
    two.send(continue_option(last >> 16, 5)).await;
    two.until(Duration::from_secs(10), "the air runes", |c| {
        tutor_held(c, 556) == 30
    })
    .await;
    two.pump(Duration::from_secs(1)).await;
    assert!(gave(&two, "Mikasi gives you 30 air runes."));
    assert!(!gave(&two, "Mikasi gives you 30 mind runes."));
    assert_eq!(tutor_held(&two, 558), 5, "the held mind runes only");
    let after: Vec<i32> = two.frames[frames..]
        .iter()
        .map(|f| i32::from(f.opcode))
        .collect();
    assert!(
        after.contains(&149),
        "the claim ends the dialogue: frames {after:?}"
    );
    tutor_logout(two).await;
}

/// The everyday shared content services live (world/content/everyday.rs):
/// the test-only probe dialogue (world/content/probe.rs, registered for
/// Fayeth, 2342, by `Options::content_probe`: a farmer whose own dialogue
/// waits on farming, so no port registers 2342 first) gives a pot and a
/// bucket and takes 10 of 100 coins, stores
/// and reads back an attribute and a varp, makes the NPC say a line and wave,
/// makes the player nod, rewards Cooking experience and sends a game message
/// with what it read back, then an item message. Checked: the inventory, the
/// varp packet, the NPC's ForceChat and animation, the player's animation,
/// the experience, the message, and the saved attribute after logout.
async fn everyday_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    use rs09_server::world::content::probe;
    let (mut one, npc) = near_npc(
        address,
        saves,
        "everyday",
        [3196, 3229, 0],
        &[(0, probe::COINS, 100)],
        |_| {},
        2342,
    )
    .await;
    converse(&mut one, npc, Press::Talk, "Everyday services probe.", 241).await;
    let before = one.skills.get(&probe::SKILL).map_or(0, |s| s.1);
    let (frames, updates, masks, messages) = (
        one.frames.len(),
        one.updates.len(),
        one.npc_masks.len(),
        one.messages.len(),
    );
    converse(&mut one, npc, Press::Next, probe::ITEM_MESSAGE, 241).await;
    // The masks and the experience arrive with the next updates.
    let index = npc as usize;
    one.until_pinging(Duration::from_secs(10), "the probe's masks", |c| {
        c.npc_masks[masks..]
            .iter()
            .any(|(i, m)| *i == index && m.chat.is_some())
            && c.updates[updates..].iter().any(|(_, u)| {
                u.extended.iter().any(|e| {
                    e.fields.iter().any(|f| {
                        matches!(f, players::Field::Animation { id, .. } if *id == probe::PLAYER_ANIMATION)
                    })
                })
            })
    })
    .await;
    let mut held: Vec<(i32, i32)> = one.containers[&93].values().copied().collect();
    held.sort_unstable();
    assert_eq!(
        held,
        [(probe::COINS, 90), (probe::BUCKET, 1), (probe::POT, 1)],
        "everyday: the inventory after the give and take"
    );
    let varp = updates::varp(probe::VARP.0, probe::VARP.1);
    assert!(
        one.frames[frames..]
            .iter()
            .any(|f| f.opcode == varp.opcode && f.payload == varp.payload),
        "everyday: the varp packet"
    );
    let npc_masks: Vec<&npcs::Mask> = one.npc_masks[masks..]
        .iter()
        .filter(|(i, _)| *i == index)
        .map(|(_, m)| m)
        .collect();
    assert!(
        npc_masks
            .iter()
            .any(|m| m.chat.as_deref() == Some(probe::CHAT.as_bytes())),
        "everyday: the NPC's ForceChat in {npc_masks:?}"
    );
    assert!(
        npc_masks
            .iter()
            .any(|m| m.animation.is_some_and(|a| a[0] == probe::NPC_ANIMATION)),
        "everyday: the NPC's animation in {npc_masks:?}"
    );
    assert!(
        npc_masks
            .iter()
            .any(|m| m.spot.is_some_and(|g| g[0] == probe::GRAPHICS)),
        "everyday: the NPC's graphics in {npc_masks:?}"
    );
    let after = one.skills.get(&probe::SKILL).map_or(0, |s| s.1);
    assert!(
        after > before,
        "everyday: Cooking experience {before} -> {after}"
    );
    let summary = probe::summary(true, 3, probe::VARP.1, probe::VARBIT.1, 25);
    assert!(
        one.messages[messages..].iter().any(|(_, m)| *m == summary),
        "everyday: the message {summary:?} among {:?}",
        &one.messages[messages..]
    );
    // Entity.setAttribute dispatched AttributeSetEvent (the event probe's
    // message names the class and the key as given).
    assert!(
        one.messages[messages..]
            .iter()
            .any(|(_, m)| m.starts_with("[event] Attribute")
                && m.contains("Set")
                && m.ends_with(probe::ATTRIBUTE)),
        "everyday: the AttributeSetEvent among {:?}",
        &one.messages[messages..]
    );
    // The second pass: buckets until one more than fits (the last drops
    // under the player), coins into the bank and one back out, the
    // equipment read, a second message.
    let messages = one.messages.len();
    let at = one.position();
    converse(&mut one, npc, Press::Next, "Probe complete.", 241).await;
    one.until_pinging(Duration::from_secs(10), "the dropped bucket", |c| {
        c.ground_ids(at).contains(&probe::BUCKET)
    })
    .await;
    assert_eq!(
        one.containers[&93].len(),
        28,
        "everyday: the inventory is full after addItemOrDrop"
    );
    let second = one.messages[messages..]
        .iter()
        .map(|(_, m)| m.clone())
        .find(|m| m.starts_with("Probe: free slots"))
        .unwrap_or_else(|| {
            panic!(
                "everyday: no second message in {:?}",
                &one.messages[messages..]
            )
        });
    // "Probe: free slots 0, bank {before} then {banked} ({in_bank}), ...":
    // five coins in, one out.
    let numbers: Vec<i32> = second
        .strip_prefix("Probe: free slots 0, bank ")
        .unwrap_or_else(|| panic!("everyday: the second message {second:?}"))
        .split(|c: char| !c.is_ascii_digit())
        .filter(|n| !n.is_empty())
        .take(2)
        .map(|n| n.parse().unwrap())
        .collect();
    assert_eq!(
        numbers[1],
        numbers[0] + probe::BANKED - 1,
        "everyday: the bank in {second:?}"
    );
    assert!(second.contains("(true)"), "everyday: inBank in {second:?}");
    // The last Continue ends the dialogue; openInterface opens the quest
    // scroll, closeInterface closes it, then openNpcShop opens the Lumbridge
    // general store (interface 620).
    let opened = one.opened.len();
    let last = one.texts.last().map_or(0, |(_, p, _)| *p);
    one.send(continue_option(last >> 16, 5)).await;
    one.until_pinging(Duration::from_secs(10), "the shop", |c| {
        c.opened[opened..].iter().any(|(_, id)| *id == 620)
    })
    .await;
    let order: Vec<i32> = one.opened[opened..].iter().map(|(_, id)| *id).collect();
    let scroll = order.iter().position(|id| *id == probe::INTERFACE);
    let shop = order.iter().position(|id| *id == 620);
    assert!(
        scroll.is_some() && scroll < shop,
        "everyday: openInterface before the shop in {order:?}"
    );
    one.writer.close(1000, "logout").await.unwrap();
    // The "/save:" attribute is saved with the character.
    let path = saves.join("players").join("everyday.json");
    let end = Instant::now() + Duration::from_secs(15);
    loop {
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        if text.contains("probe:everyday") {
            break;
        }
        assert!(Instant::now() < end, "everyday: the saved attribute");
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    eprintln!("everyday: the shared content services answered live");
}

/// The folder of the data-driven dialogue scenarios: one
/// `<name>.toml` per scenario, run as `RS09_LIVE_SCENARIOS=<name>` and, in
/// the full run, after the coded scenarios in file name order. A content
/// port adds its scenario here instead of editing this file
/// (docs/content-porting.md, step 7; the format is in
/// tests/live_dialogues/README.md).
fn dialogue_scenarios_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/live_dialogues")
}

fn dialogue_scenario_path(name: &str) -> std::path::PathBuf {
    dialogue_scenarios_dir().join(format!("{name}.toml"))
}

/// Every data-driven dialogue scenario, by name, in name order.
fn dialogue_scenarios() -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dialogue_scenarios_dir())
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "toml"))
        .map(|p| p.file_stem().unwrap().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// Reads tests/live_dialogues/<name>.toml and refuses unknown keys (a typo
/// must not skip an assertion) and an `option` without press = "pick".
fn dialogue_spec(name: &str) -> (std::path::PathBuf, toml::Table) {
    let path = dialogue_scenario_path(name);
    let text = std::fs::read_to_string(&path).unwrap();
    let spec: toml::Table =
        toml::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    // Unknown keys are refused: a typo must not skip an assertion.
    let known = |table: &toml::Table, keys: &[&str], what: &str| {
        for key in table.keys() {
            assert!(
                keys.contains(&key.as_str()),
                "{}: {what} has an unknown key {key:?} (known: {keys:?}; tests/live_dialogues/README.md)",
                path.display()
            );
        }
    };
    known(
        &spec,
        &[
            "npc",
            "at",
            "character",
            "inventory",
            "items",
            "holds",
            "end",
            "saved",
            "step",
        ],
        "the scenario",
    );
    let steps = spec
        .get("step")
        .and_then(|v| v.as_array())
        .unwrap_or_else(|| panic!("{}: no [[step]] tables", path.display()));
    for (i, step) in steps.iter().enumerate() {
        let step = step
            .as_table()
            .unwrap_or_else(|| panic!("{}: step {i} is not a table", path.display()));
        known(
            step,
            &["press", "option", "expect", "chatbox", "lines"],
            &format!("step {i}"),
        );
        assert_eq!(
            step.contains_key("option"),
            step.get("press").and_then(|p| p.as_str()) == Some("pick"),
            "{}: step {i}: `option` goes with press = \"pick\" and only with it",
            path.display()
        );
    }
    (path, spec)
}

/// Every data-driven dialogue scenario parses and has only known keys: checked
/// without the cache, so a malformed file fails even where the live world
/// is skipped.
#[test]
fn dialogue_scenario_files_are_well_formed() {
    let names = dialogue_scenarios();
    assert!(!names.is_empty(), "no tests/live_dialogues/*.toml");
    for name in names {
        let (path, spec) = dialogue_spec(&name);
        for key in ["npc", "at", "step"] {
            assert!(spec.contains_key(key), "{}: no `{key}`", path.display());
        }
    }
}

/// One data-driven dialogue scenario (tests/live_dialogues/<name>.toml): a
/// character made from traceone's save at `at` with `inventory`, Talk-to on
/// the NPC `npc` and the scripted steps, each waiting for its `expect` text
/// on its `chatbox` (and, with `lines`, those texts in order among the
/// step's), then the end: `close` (the last Continue closes the chatbox and
/// nothing more is said) or `stay` (logs out with the dialogue open). With
/// `items`, the inventory then holds that many stacks; with `holds`, exactly
/// those `[id, amount]` stacks.
async fn dialogue_scenario(address: std::net::SocketAddr, saves: &std::path::Path, name: &str) {
    let (_, spec) = dialogue_spec(name);
    let int = |v: &toml::Value| v.as_integer().unwrap() as i32;
    let character = spec
        .get("character")
        .and_then(|v| v.as_str())
        .unwrap_or(name)
        .to_owned();
    assert!(
        character.len() <= 12,
        "{name}: the character name {character:?} is longer than 12"
    );
    let at: Vec<i32> = spec["at"].as_array().unwrap().iter().map(int).collect();
    let inventory: Vec<(i32, i32, i32)> =
        spec.get("inventory")
            .and_then(|v| v.as_array())
            .map_or(Vec::new(), |items| {
                items
                    .iter()
                    .map(|i| {
                        let i: Vec<i32> = i.as_array().unwrap().iter().map(int).collect();
                        (i[0], i[1], i[2])
                    })
                    .collect()
            });
    // One NPC type or a list of them (any of which will do).
    let ids: Vec<i32> = match &spec["npc"] {
        toml::Value::Array(ids) => ids.iter().map(int).collect(),
        id => vec![int(id)],
    };
    let (mut one, npc) = near_npc_of(
        address,
        saves,
        &character,
        [at[0], at[1], at[2]],
        &inventory,
        |_| {},
        &ids,
    )
    .await;
    let steps = spec["step"].as_array().unwrap();
    for (i, step) in steps.iter().enumerate() {
        let step = step.as_table().unwrap();
        let press = match step["press"].as_str().unwrap() {
            "talk" => Press::Talk,
            "next" => Press::Next,
            "pick" => {
                let option = step["option"].as_str().unwrap().to_owned();
                Press::Pick(Box::leak(option.into_boxed_str()))
            }
            other => panic!("{name} step {i}: press {other:?} (talk, next or pick)"),
        };
        let expect = step["expect"].as_str().unwrap();
        let from = one.texts.len();
        match press {
            Press::Talk => talk_to_any(&mut one, &ids, expect, int(&step["chatbox"])).await,
            press => converse(&mut one, npc, press, expect, int(&step["chatbox"])).await,
        }
        if let Some(lines) = step.get("lines").and_then(|v| v.as_array()) {
            let lines: Vec<String> = lines
                .iter()
                .map(|l| l.as_str().unwrap().to_owned())
                .collect();
            let said = said_since(&one, from);
            assert!(
                said.windows(lines.len()).any(|w| w == lines.as_slice()),
                "{name} step {i}: the lines {lines:?} in order among {said:?}"
            );
        }
    }
    if let Some(items) = spec.get("items") {
        assert_eq!(
            one.containers.get(&93).map_or(0, |c| c.len()),
            int(items) as usize,
            "{name}: the inventory's stacks"
        );
    }
    if let Some(holds) = spec.get("holds").and_then(|v| v.as_array()) {
        let mut expected: Vec<(i32, i32)> = holds
            .iter()
            .map(|h| {
                let h: Vec<i32> = h.as_array().unwrap().iter().map(int).collect();
                (h[0], h[1])
            })
            .collect();
        let mut held: Vec<(i32, i32)> = one
            .containers
            .get(&93)
            .map_or(Vec::new(), |c| c.values().copied().collect());
        expected.sort_unstable();
        held.sort_unstable();
        assert_eq!(
            held, expected,
            "{name}: the inventory's [id, amount] stacks"
        );
    }
    let players = saves.join("players");
    let before = save_stamp(&players, &character);
    match spec.get("end").and_then(|v| v.as_str()).unwrap_or("close") {
        "close" => conversation_ends(one).await,
        "stay" => {
            one.writer.close(1000, "logout").await.unwrap();
            tokio::time::sleep(Duration::from_secs(2)).await;
        }
        other => panic!("{name}: end {other:?} (close or stay)"),
    }
    // `saved`: JSON pointers into the logout's save and the values they hold.
    if let Some(saved) = spec.get("saved").and_then(|v| v.as_table()) {
        let expected: Vec<(String, Value)> = saved
            .iter()
            .map(|(pointer, value)| (pointer.clone(), serde_json::to_value(value).unwrap()))
            .collect();
        let save = logout_save(
            &players,
            &character,
            before,
            "the saved values",
            None,
            |save| {
                expected
                    .iter()
                    .all(|(pointer, value)| save.pointer(pointer) == Some(value))
            },
        )
        .await;
        for (pointer, value) in &expected {
            assert_eq!(
                save.pointer(pointer),
                Some(value),
                "{name}: the save's {pointer}"
            );
        }
    }
    eprintln!("{name}: the dialogue scenario passed");
}

/// The folder of the data-driven quest scenarios (the quest-content kit,
/// docs/quest-kit.md): one `<name>.toml` per quest port, run as
/// `RS09_LIVE_SCENARIOS=<name>` and, in the full run, after the quests
/// scenario in file name order. The format is in tests/live_quests/README.md.
fn quest_scenarios_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/live_quests")
}

fn quest_scenario_path(name: &str) -> std::path::PathBuf {
    quest_scenarios_dir().join(format!("{name}.toml"))
}

/// Every data-driven quest scenario, by name, in name order.
fn quest_scenarios() -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(quest_scenarios_dir())
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "toml"))
        .map(|p| p.file_stem().unwrap().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// The registered quest class of a `Quests` constant (table::ORIGINAL).
fn quest_row(constant: &str) -> &'static rs09_server::world::quests::Original {
    rs09_server::world::quests::table::ORIGINAL
        .iter()
        .find(|q| q.quest == constant)
        .unwrap_or_else(|| panic!("no registered quest class for {constant}"))
}

/// The kinds of a quest scenario step: exactly one of these keys leads it
/// (press with reward is the Continue that finishes).
const QUEST_STEP_KINDS: [&str; 9] = [
    "journal", "press", "stage", "points", "set", "close", "reward", "xp", "goto",
];

/// Reads tests/live_quests/<name>.toml, refusing unknown keys (a typo must
/// not skip an assertion), a step without exactly one kind, and a dialogue
/// key on a step that is not a dialogue step.
fn quest_spec(name: &str) -> (std::path::PathBuf, toml::Table) {
    let path = quest_scenario_path(name);
    let text = std::fs::read_to_string(&path).unwrap();
    let spec: toml::Table =
        toml::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let known = |table: &toml::Table, keys: &[&str], what: &str| {
        for key in table.keys() {
            assert!(
                keys.contains(&key.as_str()),
                "{}: {what} has an unknown key {key:?} (known: {keys:?}; tests/live_quests/README.md)",
                path.display()
            );
        }
    };
    known(
        &spec,
        &[
            "quest",
            "npc",
            "at",
            "character",
            "inventory",
            "stages",
            "items",
            "holds",
            "absent",
            "configs",
            "step",
        ],
        "the scenario",
    );
    for key in ["quest", "npc", "at", "step"] {
        assert!(spec.contains_key(key), "{}: no `{key}`", path.display());
    }
    quest_row(spec["quest"].as_str().expect("quest is a Quests constant"));
    let steps = spec["step"]
        .as_array()
        .unwrap_or_else(|| panic!("{}: no [[step]] tables", path.display()));
    let mut staged = false;
    for (i, step) in steps.iter().enumerate() {
        let step = step
            .as_table()
            .unwrap_or_else(|| panic!("{}: step {i} is not a table", path.display()));
        let kinds: Vec<&str> = QUEST_STEP_KINDS
            .iter()
            .copied()
            .filter(|k| step.contains_key(*k))
            .collect();
        let what = format!("step {i}");
        match kinds.as_slice() {
            ["journal"] => known(step, &["journal"], &what),
            ["press"] => {
                known(
                    step,
                    &["press", "option", "expect", "chatbox", "lines", "holds"],
                    &what,
                );
                assert_eq!(
                    step.contains_key("option"),
                    step["press"].as_str() == Some("pick"),
                    "{}: {what}: `option` goes with press = \"pick\" and only with it",
                    path.display()
                );
                let ends = step["press"].as_str() == Some("end");
                for key in ["expect", "chatbox"] {
                    assert_eq!(
                        step.contains_key(key),
                        !ends,
                        "{}: {what}: `{key}` goes with every press but \"end\"",
                        path.display()
                    );
                }
            }
            ["press", "reward"] => {
                known(step, &["press", "reward"], &what);
                assert_eq!(
                    step["press"].as_str(),
                    Some("next"),
                    "{}: {what}: reward goes with press = \"next\"",
                    path.display()
                );
            }
            ["stage"] => {
                known(step, &["stage"], &what);
                staged = true;
            }
            ["points"] => known(step, &["points"], &what),
            ["xp"] => known(step, &["xp"], &what),
            ["set"] => known(step, &["set"], &what),
            ["close"] => known(step, &["close"], &what),
            ["goto"] => {
                known(step, &["goto", "npc"], &what);
                let goto = step["goto"].as_array();
                assert!(
                    goto.is_some_and(|g| g.len() == 3 && g.iter().all(|v| v.is_integer())),
                    "{}: {what}: goto is [x, y, z]",
                    path.display()
                );
            }
            other => panic!(
                "{}: {what} has the kinds {other:?}: exactly one of {QUEST_STEP_KINDS:?} (or press with reward)",
                path.display()
            ),
        }
    }
    assert!(
        staged,
        "{}: no `stage` step (the save check needs the final stage)",
        path.display()
    );
    (path, spec)
}

/// Every data-driven quest scenario parses, has only known keys and names a
/// registered quest: checked without the cache.
#[test]
fn quest_scenario_files_are_well_formed() {
    let names = quest_scenarios();
    assert!(!names.is_empty(), "no tests/live_quests/*.toml");
    for name in names {
        quest_spec(&name);
    }
}

/// One data-driven quest scenario (tests/live_quests/<name>.toml): a
/// character made from traceone's save at `at` with `inventory` and the
/// saved `stages`, near the NPC `npc`, then the steps in order: `journal`
/// (the quest-tab button of the quest: each line a substring of a text sent
/// to the journal, 275), dialogue steps as in tests/live_dialogues (and
/// press = "end": the Continue that closes the chatbox with nothing said),
/// press = "next" with `reward` (the Continue that finishes: the reward
/// screen 277 opened with those texts), `stage` (the quest's tab config at
/// that stage: its varp's last value), `points` (the points varp 101), `set`
/// (`::setqueststage`, the original's command), `close` (closes the open
/// interface) and `goto` (`::tele x y z`, the original's command, and with
/// `npc` the NPC type the next dialogue steps talk to, waited for in view:
/// a quest whose NPCs are far apart). Then `items`/`holds` as in a dialogue scenario, the logout's
/// save (the last `stage` and `points` kept) and a returning login with the
/// same points and tab config.
async fn quest_scenario(address: std::net::SocketAddr, saves: &std::path::Path, name: &str) {
    const JOURNAL: i32 = 275;
    const REWARD: i32 = 277;
    const POINTS_VARP: i32 = 101;
    let (_, spec) = quest_spec(name);
    let int = |v: &toml::Value| v.as_integer().unwrap() as i32;
    let row = quest_row(spec["quest"].as_str().unwrap());
    let character = spec
        .get("character")
        .and_then(|v| v.as_str())
        .unwrap_or(name)
        .to_owned();
    assert!(
        character.len() <= 12,
        "{name}: the character name {character:?} is longer than 12"
    );
    let at: Vec<i32> = spec["at"].as_array().unwrap().iter().map(int).collect();
    let stacks = |key: &str| -> Vec<Vec<i32>> {
        spec.get(key)
            .and_then(|v| v.as_array())
            .map_or(Vec::new(), |items| {
                items
                    .iter()
                    .map(|i| i.as_array().unwrap().iter().map(int).collect())
                    .collect()
            })
    };
    let inventory: Vec<(i32, i32, i32)> = stacks("inventory")
        .iter()
        .map(|i| (i[0], i[1], i[2]))
        .collect();
    let stages: Vec<(i32, i32)> =
        spec.get("stages")
            .and_then(|v| v.as_array())
            .map_or(Vec::new(), |s| {
                s.iter()
                    .map(|e| {
                        let e = e.as_array().unwrap();
                        (quest_row(e[0].as_str().unwrap()).index, int(&e[1]))
                    })
                    .collect()
            });
    let edit = move |save: &mut Value| {
        if !stages.is_empty() {
            save["quests"]["questStages"] = Value::Array(
                stages
                    .iter()
                    .map(|(index, stage)| {
                        serde_json::json!({"questId": index.to_string(),
                            "questStage": stage.to_string()})
                    })
                    .collect(),
            );
        }
    };
    let (mut one, mut npc) = near_npc(
        address,
        saves,
        &character,
        [at[0], at[1], at[2]],
        &inventory,
        edit,
        int(&spec["npc"]),
    )
    .await;
    let last_varp = |c: &Client, id: i32| {
        varps(c)
            .iter()
            .rev()
            .find(|(_, v, _)| *v == id)
            .map(|(_, _, value)| *value)
    };
    // The quest's tab config at a stage: the scenario's `configs` row for a
    // class that overrides getConfig, else Quest.getConfig's base body.
    let overrides: Vec<Vec<i32>> = stacks("configs");
    let config = |stage: i32| -> (i32, i32) {
        if !overrides.is_empty() {
            let row = overrides
                .iter()
                .find(|c| c[0] == stage)
                .unwrap_or_else(|| panic!("{name}: no `configs` row for stage {stage}"));
            return (row[1], row[2]);
        }
        let c = rs09_server::world::player_tabs::quests::base_config(row.configs, stage)
            .unwrap_or_else(|e| panic!("{name}: the config of stage {stage}: {e:?}"));
        assert_eq!(c.len(), 2, "{name}: a varbit config is not checked yet");
        (c[0], c[1])
    };
    let (mut final_stage, mut final_points) = (None, 0);
    let steps = spec["step"].as_array().unwrap();
    for (i, step) in steps.iter().enumerate() {
        let step = step.as_table().unwrap();
        let what = format!("{name} step {i}");
        if let Some(lines) = step.get("journal").and_then(|v| v.as_array()) {
            let from = one.texts.len();
            one.send(button(274, row.button)).await;
            let lines: Vec<&str> = lines.iter().map(|l| l.as_str().unwrap()).collect();
            one.until(Duration::from_secs(5), &what, |c| {
                lines.iter().all(|l| {
                    c.texts[from..]
                        .iter()
                        .any(|(_, at, t)| at >> 16 == JOURNAL && t.contains(l))
                })
            })
            .await;
        } else if let Some(reward) = step.get("reward").and_then(|v| v.as_array()) {
            let last = one.texts.last().map_or(0, |(_, p, _)| *p);
            let from = one.texts.len();
            one.send(continue_option(last >> 16, 5)).await;
            let reward: Vec<&str> = reward.iter().map(|l| l.as_str().unwrap()).collect();
            one.until_pinging(Duration::from_secs(20), &what, |c| {
                c.opened.iter().any(|(_, id)| *id == REWARD)
                    && reward.iter().all(|l| {
                        c.texts[from..]
                            .iter()
                            .any(|(_, at, t)| at >> 16 == REWARD && t == l)
                    })
            })
            .await;
        } else if let Some(press) = step.get("press").and_then(|v| v.as_str()) {
            if press == "end" {
                let last = one.texts.last().map_or(0, |(_, p, _)| *p);
                let (frames, texts) = (one.frames.len(), one.texts.len());
                one.send(continue_option(last >> 16, 5)).await;
                one.pump(Duration::from_secs(2)).await;
                assert!(
                    one.frames[frames..].iter().any(|f| f.opcode == 149),
                    "{what}: the end closes the chatbox (149)"
                );
                assert_eq!(
                    one.texts.len(),
                    texts,
                    "{what}: nothing is said after the end"
                );
                continue;
            }
            let press = match press {
                "talk" => Press::Talk,
                "next" => Press::Next,
                "pick" => {
                    let option = step["option"].as_str().unwrap().to_owned();
                    Press::Pick(Box::leak(option.into_boxed_str()))
                }
                other => panic!("{what}: press {other:?} (talk, next, pick or end)"),
            };
            let from = one.texts.len();
            let expect = step["expect"].as_str().unwrap();
            converse(&mut one, npc, press, expect, int(&step["chatbox"])).await;
            if let Some(lines) = step.get("lines").and_then(|v| v.as_array()) {
                let lines: Vec<String> = lines
                    .iter()
                    .map(|l| l.as_str().unwrap().to_owned())
                    .collect();
                let said = said_since(&one, from);
                assert!(
                    said.windows(lines.len()).any(|w| w == lines.as_slice()),
                    "{what}: the lines {lines:?} in order among {said:?}"
                );
            }
            if let Some(holds) = step.get("holds").and_then(|v| v.as_array()) {
                // Exactly these [id, amount] stacks once the step's container
                // update arrives (a hand-in's removal).
                let mut expected: Vec<(i32, i32)> = holds
                    .iter()
                    .map(|h| {
                        let h: Vec<i32> = h.as_array().unwrap().iter().map(int).collect();
                        (h[0], h[1])
                    })
                    .collect();
                expected.sort_unstable();
                let held = |c: &Client| {
                    let mut held: Vec<(i32, i32)> = c
                        .containers
                        .get(&93)
                        .map_or(Vec::new(), |c| c.values().copied().collect());
                    held.sort_unstable();
                    held
                };
                one.until(Duration::from_secs(5), &what, |c| held(c) == expected)
                    .await;
            }
        } else if let Some(xp) = step.get("xp").and_then(|v| v.as_array()) {
            // The skill's experience as the skill packet last sent it.
            let (skill, experience) = (int(&xp[0]), int(&xp[1]));
            one.until(Duration::from_secs(5), &what, |c| {
                c.skills.get(&skill).is_some_and(|(_, e)| *e == experience)
            })
            .await;
        } else if let Some(stage) = step.get("stage") {
            let stage = int(stage);
            let (varp, value) = config(stage);
            one.until(Duration::from_secs(5), &what, |c| {
                last_varp(c, varp) == Some(value)
            })
            .await;
            final_stage = Some(stage);
        } else if let Some(points) = step.get("points") {
            let points = int(points);
            one.until(Duration::from_secs(5), &what, |c| {
                last_varp(c, POINTS_VARP) == Some(points)
            })
            .await;
            final_points = points;
        } else if let Some(stage) = step.get("set") {
            let stage = int(stage);
            let said = one.messages.len();
            one.send(command(&format!("setqueststage {} {stage}", row.index)))
                .await;
            let reply = format!("to stage {stage}");
            one.until(Duration::from_secs(5), &what, |c| {
                c.messages[said..].iter().any(|(_, m)| m.contains(&reply))
            })
            .await;
        } else if step.contains_key("close") {
            one.send(close_interface()).await;
            one.pump(Duration::from_millis(1200)).await;
        } else if let Some(goto) = step.get("goto").and_then(|v| v.as_array()) {
            let to: Vec<i32> = goto.iter().map(int).collect();
            let to = [to[0], to[1], to[2]];
            one.send(command(&format!("tele {} {} {}", to[0], to[1], to[2])))
                .await;
            one.until_pinging(Duration::from_secs(10), &what, |c| c.position() == to)
                .await;
            if let Some(id) = step.get("npc").map(int) {
                let find = move |c: &Client| {
                    c.npcs
                        .actors
                        .iter()
                        .find(|(_, n)| n.type_id == id)
                        .map(|(i, _)| *i as i32)
                };
                one.until_pinging(Duration::from_secs(15), &what, |c| find(c).is_some())
                    .await;
                npc = find(&one).unwrap();
            }
        }
    }
    if let Some(items) = spec.get("items") {
        assert_eq!(
            one.containers.get(&93).map_or(0, |c| c.len()),
            int(items) as usize,
            "{name}: the inventory's stacks"
        );
    }
    if spec.contains_key("holds") {
        let mut expected: Vec<(i32, i32)> = stacks("holds").iter().map(|h| (h[0], h[1])).collect();
        let mut held: Vec<(i32, i32)> = one
            .containers
            .get(&93)
            .map_or(Vec::new(), |c| c.values().copied().collect());
        expected.sort_unstable();
        held.sort_unstable();
        assert_eq!(
            held, expected,
            "{name}: the inventory's [id, amount] stacks"
        );
    }
    // The save keeps the stage and the points; a returning login reads them.
    let final_stage = final_stage.unwrap();
    let players = saves.join("players");
    let before = save_stamp(&players, &character);
    one.writer.close(1000, "logout").await.unwrap();
    let (index, points, stage) = (
        row.index.to_string(),
        final_points.to_string(),
        final_stage.to_string(),
    );
    let absent: Vec<String> =
        spec.get("absent")
            .and_then(|v| v.as_array())
            .map_or(Vec::new(), |keys| {
                keys.iter()
                    .map(|k| k.as_str().unwrap().to_owned())
                    .collect()
            });
    let save = logout_save(&players, &character, before, "the quest state", None, |s| {
        s["quests"]["points"] == points.as_str()
            && s["quests"]["questStages"].as_array().is_some_and(|stages| {
                stages
                    .iter()
                    .any(|q| q["questId"] == index.as_str() && q["questStage"] == stage.as_str())
            })
    })
    .await;
    let saved: Vec<&str> = save["attributes"].as_array().map_or(Vec::new(), |a| {
        a.iter().filter_map(|e| e["key"].as_str()).collect()
    });
    for key in &absent {
        assert!(
            !saved.contains(&key.as_str()),
            "{name}: the saved attribute {key} is still there: {saved:?}"
        );
    }
    tokio::time::sleep(Duration::from_secs(2)).await;
    let mut again = enter(address, &character).await;
    let (varp, value) = config(final_stage);
    again
        .until(
            Duration::from_secs(5),
            "the quest state after the login",
            |c| {
                last_varp(c, POINTS_VARP) == Some(final_points) && last_varp(c, varp) == Some(value)
            },
        )
        .await;
    again.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
    eprintln!("{name}: the quest scenario passed");
}

/// The folder of the data-driven listener scenarios (the listener kit,
/// docs/content-porting.md): one `<name>.toml` per scenario, run as
/// `RS09_LIVE_SCENARIOS=<name>` and, in the full run, after the dialogue
/// scenarios in file name order. The format is in
/// tests/live_listeners/README.md.
fn listener_scenarios_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/live_listeners")
}

fn listener_scenario_path(name: &str) -> std::path::PathBuf {
    listener_scenarios_dir().join(format!("{name}.toml"))
}

/// Every data-driven listener scenario, by name, in name order.
fn listener_scenarios() -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(listener_scenarios_dir())
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "toml"))
        .map(|p| p.file_stem().unwrap().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// Reads tests/live_listeners/<name>.toml and refuses unknown keys, a step
/// without exactly one target (`npc` or `scenery`) and a step without an
/// expectation.
fn listener_spec(name: &str) -> (std::path::PathBuf, toml::Table) {
    let path = listener_scenario_path(name);
    let text = std::fs::read_to_string(&path).unwrap();
    let spec: toml::Table =
        toml::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let known = |table: &toml::Table, keys: &[&str], what: &str| {
        for key in table.keys() {
            assert!(
                keys.contains(&key.as_str()),
                "{}: {what} has an unknown key {key:?} (known: {keys:?}; tests/live_listeners/README.md)",
                path.display()
            );
        }
    };
    known(
        &spec,
        &["at", "character", "inventory", "step"],
        "the scenario",
    );
    assert!(spec.contains_key("at"), "{}: no `at`", path.display());
    let steps = spec
        .get("step")
        .and_then(|v| v.as_array())
        .unwrap_or_else(|| panic!("{}: no [[step]] tables", path.display()));
    for (i, step) in steps.iter().enumerate() {
        let step = step
            .as_table()
            .unwrap_or_else(|| panic!("{}: step {i} is not a table", path.display()));
        known(
            step,
            &[
                "npc",
                "scenery",
                "option",
                "message",
                "interface",
                "text",
                "loc",
            ],
            &format!("step {i}"),
        );
        assert!(
            step.contains_key("npc") != step.contains_key("scenery"),
            "{}: step {i}: one target, `npc` or `scenery`",
            path.display()
        );
        assert!(
            step.contains_key("option"),
            "{}: step {i}: no `option`",
            path.display()
        );
        assert!(
            ["message", "interface", "text", "loc"]
                .iter()
                .any(|k| step.contains_key(*k)),
            "{}: step {i}: no expectation (`message`, `interface`, `text` or `loc`)",
            path.display()
        );
    }
    (path, spec)
}

/// Every data-driven listener scenario parses and has only known keys:
/// checked without the cache, so a malformed file fails even where the live
/// world is skipped.
#[test]
fn listener_scenario_files_are_well_formed() {
    let names = listener_scenarios();
    assert!(!names.is_empty(), "no tests/live_listeners/*.toml");
    for name in names {
        listener_spec(&name);
    }
}

/// An NPC option by its index in the definition (1 to 5): NPC_ACTION_1..5.
fn npc_option(option: i32, index: i32) -> Frame {
    match option {
        1 => frame(78, &[&le16(index)]),
        2 => frame(3, &[&la16(index)]),
        3 => frame(148, &[&sa16(index)]),
        4 => frame(30, &[&be16(index)]),
        5 => frame(218, &[&le16(index)]),
        other => panic!("NPC option {other} (1 to 5)"),
    }
}

/// A scenery option by its index in the definition (1 to 5):
/// OBJECT_ACTION_1..5.
fn scenery_option(option: i32, id: i32, x: i32, y: i32) -> Frame {
    match option {
        1 => frame(254, &[&le16(x), &sa16(id), &be16(y)]),
        2 => frame(194, &[&la16(y), &le16(x), &be16(id)]),
        3 => frame(84, &[&la16(id), &la16(y), &le16(x)]),
        4 => frame(247, &[&le16(y), &la16(x), &be16(id)]),
        5 => frame(170, &[&la16(id), &la16(x), &la16(y)]),
        other => panic!("scenery option {other} (1 to 5)"),
    }
}

/// One data-driven listener scenario (tests/live_listeners/<name>.toml): a
/// character made from traceone's save at `at` with `inventory`, then each
/// step: the option `option` of an NPC of type `npc` in view (sent again
/// where it now stands when the walk to it ends short) or of the scenery
/// `scenery` = [id, x, y] on the character's plane, waiting until the step
/// brings everything it expects: a game message containing `message`, the
/// interface `interface` opened, an interface text containing `text`, the
/// scenery `loc` = [id, x, y] added.
async fn listener_scenario(address: std::net::SocketAddr, saves: &std::path::Path, name: &str) {
    let (_, spec) = listener_spec(name);
    let int = |v: &toml::Value| v.as_integer().unwrap() as i32;
    let ints = |v: &toml::Value| -> Vec<i32> { v.as_array().unwrap().iter().map(int).collect() };
    let character = spec
        .get("character")
        .and_then(|v| v.as_str())
        .unwrap_or(name)
        .to_owned();
    assert!(
        character.len() <= 12,
        "{name}: the character name {character:?} is longer than 12"
    );
    let at = ints(&spec["at"]);
    let inventory: Vec<(i32, i32, i32)> =
        spec.get("inventory")
            .and_then(|v| v.as_array())
            .map_or(Vec::new(), |items| {
                items
                    .iter()
                    .map(|i| {
                        let i = ints(i);
                        (i[0], i[1], i[2])
                    })
                    .collect()
            });
    write_save_with(
        &saves.join("players"),
        "traceone",
        &character,
        [at[0], at[1], at[2]],
        &inventory,
        |_| {},
    );
    let mut one = enter(address, &character).await;
    one.until(Duration::from_secs(15), "the rebuild", |c| c.base.is_some())
        .await;
    for (i, step) in spec["step"].as_array().unwrap().iter().enumerate() {
        let step = step.as_table().unwrap();
        let option = int(&step["option"]);
        let message = step
            .get("message")
            .and_then(|v| v.as_str())
            .map(str::to_owned);
        let interface = step.get("interface").map(int);
        let text = step.get("text").and_then(|v| v.as_str()).map(str::to_owned);
        let loc = step.get("loc").map(ints);
        let plane = at[2];
        let from = (
            one.messages.len(),
            one.opened.len(),
            one.texts.len(),
            one.loc_changes.len(),
        );
        let done = move |c: &Client| {
            message
                .as_deref()
                .is_none_or(|m| c.messages[from.0..].iter().any(|(_, t)| t.contains(m)))
                && interface.is_none_or(|id| c.opened[from.1..].iter().any(|(_, o)| *o == id))
                && text
                    .as_deref()
                    .is_none_or(|m| c.texts[from.2..].iter().any(|(_, _, t)| t.contains(m)))
                && loc.as_ref().is_none_or(|l| {
                    c.loc_changes[from.3..]
                        .iter()
                        .any(|(_, tile, id)| *tile == [l[1], l[2], plane] && *id == Some(l[0]))
                })
        };
        let what = format!("{name} step {i}");
        if let Some(npc) = step.get("npc").map(int) {
            let find = move |c: &Client| {
                c.npcs
                    .actors
                    .iter()
                    .find(|(_, n)| n.type_id == npc)
                    .map(|(i, _)| *i as i32)
            };
            one.until(
                Duration::from_secs(15),
                &format!("{what}: NPC {npc} in view"),
                |c| find(c).is_some(),
            )
            .await;
            npc_action_until(
                &mut one,
                &what,
                find,
                |index| npc_option(option, index),
                &done,
            )
            .await;
        } else {
            let s = ints(&step["scenery"]);
            one.send(scenery_option(option, s[0], s[1], s[2])).await;
            one.until_pinging(Duration::from_secs(20), &what, &done)
                .await;
        }
    }
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
    eprintln!("{name}: the listener scenario passed");
}

/// The varps the client was sent (60 and its large form 226), the last
/// value of each.
fn client_varps(c: &Client) -> HashMap<i32, i32> {
    let mut out = HashMap::new();
    for f in &c.frames {
        let b = &f.payload;
        match f.opcode {
            // p2add(id), p1neg(value).
            60 if b.len() == 3 => {
                let id = (i32::from(b[0]) << 8) | i32::from(b[1].wrapping_sub(128));
                out.insert(id, i32::from(0u8.wrapping_sub(b[2]) as i8));
            }
            // p4(value), p2add(id).
            226 if b.len() == 6 => {
                let value = i32::from_be_bytes([b[0], b[1], b[2], b[3]]);
                let id = (i32::from(b[4]) << 8) | i32::from(b[5].wrapping_sub(128));
                out.insert(id, value);
            }
            _ => {}
        }
    }
    out
}

/// A varbit's (varp, start bit, end bit) from the pinned cache.
fn cache_varbit(id: i32) -> (i32, i32, i32) {
    use rs09_cache::{
        Limits,
        archive::Archive,
        store::{StorageMode, Store},
    };
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let store = Store::open(
        &root.join("assets/cache"),
        StorageMode::File,
        Limits::default(),
    )
    .unwrap();
    let mut archive = Arc::new(Archive::open(store, 22, None, Limits::default()).unwrap());
    let registry = rs09_server::definitions::varbit::Registry::default();
    let d = registry.for_id(id, &mut archive).unwrap();
    let d = d.read();
    (d.varp_id, d.start_bit, d.end_bit)
}

fn client_varbit(c: &Client, (varp, start, end): (i32, i32, i32)) -> Option<i32> {
    let value = *client_varps(c).get(&varp)?;
    let mask = if end - start >= 31 {
        -1
    } else {
        (1 << (end - start + 1)) - 1
    };
    Some((value >> start) & mask)
}

/// Farming (docs/farming.md). `farmload`'s save holds a CropGrowth with
/// potatoes at stage 1 in the north-west Falador allotment (varbit 708,
/// protected so no disease roll lands): the parse sets the patch's varbit
/// (state 7) and the client gets it, over the stale state 3 the file's own
/// `core_data.varp` holds for the patch (parsed before the timers, so the
/// parse's write must reach the projected varps that the load publishes);
/// `::grow` (MiscCommandSet, the original's way to grow every patch one
/// stage) moves it to 8, and the logout save holds the patch at stage 2,
/// state 8.
/// FarmingPatchZone: a Farming level 1 player standing in the Falador
/// farming region (12083) is visited by Githan (7122) after 500 ticks in
/// the zone (about five minutes): the NPC appears, SpiritDialogue's first
/// line opens, and its continue ends the dialogue and poofs Githan.
async fn patch_zone_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let at = [3052, 3300, 0];
    write_save_with(&players, "traceone", "githanlow", at, &[], |save| {
        save["skills"][19]["static"] = Value::String("1".into());
        save["skills"][19]["dynamic"] = Value::String("1".into());
    });
    let mut one = enter(address, "githanlow").await;
    let started = Instant::now();
    let texts = one.texts.len();
    let opened = one.opened.len();
    let line = "In case you didn't know, you don't have to stand by your Farming patch. \
                Your crops will grow even if you're not around.";
    let joined = |c: &Client| {
        c.texts[texts..]
            .iter()
            .filter(|(_, p, _)| (241..=244).contains(&(p >> 16)))
            .map(|(_, _, t)| t.as_str())
            .collect::<Vec<_>>()
            .join(" ")
    };
    one.until_pinging(Duration::from_secs(420), "Githan's first line", |c| {
        joined(c).contains(line)
    })
    .await;
    let waited = started.elapsed();
    assert!(
        waited >= Duration::from_secs(280),
        "Githan came after {waited:?}, before 500 ticks"
    );
    one.until_pinging(Duration::from_secs(10), "Githan shown", |c| {
        !nearest_npcs(c, &[7122]).is_empty()
    })
    .await;
    let chat = one.opened[opened..]
        .iter()
        .rev()
        .map(|(_, id)| *id)
        .find(|id| (241..=244).contains(id))
        .expect("an NPC chat interface");
    one.send(continue_option(chat, chat - 236)).await;
    one.until_pinging(Duration::from_secs(20), "Githan poofed", |c| {
        nearest_npcs(c, &[7122]).is_empty()
    })
    .await;
    eprintln!("githanlow: Githan's first line after {waited:?}, then the poof");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// TheDigSiteListeners' "steal-from" on the Dig Site workmen: at Thieving
/// 1 the level check refuses; at 99 (outside the quest's stage 3, so the
/// post-quest table) a success queues the script, which gives one of the
/// rolled item ("You steal something."); a failure stuns. Attempts repeat
/// until one succeeds.
async fn digsite_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let said =
        |c: &Client, from: usize, text: &str| c.messages[from..].iter().any(|(_, m)| m == text);
    let start = [3356, 3387, 0];
    let workman = |c: &Client| {
        nearest_npcs(c, &[613, 4564, 4565])
            .first()
            .map(|(i, _)| *i as i32)
    };
    write_save(&players, "traceone", "digsitelow", start, &[]);
    let mut low = enter(address, "digsitelow").await;
    low.until_pinging(Duration::from_secs(15), "a workman in view", |c| {
        workman(c).is_some()
    })
    .await;
    let from = low.messages.len();
    npc_action_until(&mut low, "the level refusal", workman, npc_option3, |c| {
        said(c, from, "You need a Thieving level of 25 to do that.")
    })
    .await;
    eprintln!("digsitelow: refused at Thieving 1");
    low.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    write_save_with(&players, "traceone", "digsitethief", start, &[], |save| {
        save["skills"][17]["static"] = Value::String("99".into());
        save["skills"][17]["dynamic"] = Value::String("99".into());
    });
    let mut thief = enter(address, "digsitethief").await;
    thief
        .until_pinging(Duration::from_secs(15), "a workman in view", |c| {
            workman(c).is_some()
        })
        .await;
    let loot = [670, 995, 954, 1925, 1059, 952];
    let held = |c: &Client| {
        c.containers.get(&93).map_or(0, |slots| {
            slots
                .values()
                .filter(|(id, _)| loot.contains(id))
                .map(|(_, n)| *n)
                .sum::<i32>()
        })
    };
    let (mut successes, mut failures, mut unanswered) = (0, 0, 0);
    for _ in 0..16 {
        let from = thief.messages.len();
        let before = held(&thief);
        let index = workman(&thief).expect("a workman is still in view");
        thief.send(npc_option3(index)).await;
        let mut stunned = false;
        for _ in 0..12 {
            thief.pump(Duration::from_secs(1)).await;
            stunned = said(&thief, from, "You have been stunned.");
            if stunned || held(&thief) > before {
                break;
            }
        }
        if held(&thief) > before {
            successes += 1;
            assert!(
                said(&thief, from, "You attempt to pick the workman's pocket..."),
                "the attempt's message"
            );
            thief
                .until_pinging(Duration::from_secs(5), "the script's message", |c| {
                    said(c, from, "You steal something.")
                })
                .await;
            assert_eq!(held(&thief), before + 1, "one of the first rolled item");
            break;
        }
        if stunned {
            failures += 1;
            assert!(said(&thief, from, "You fail to pick the workman's pocket."));
            thief.pump(Duration::from_secs(4)).await;
        } else {
            unanswered += 1;
        }
    }
    assert_eq!(
        successes, 1,
        "digsitethief never succeeded in sixteen clicks"
    );
    eprintln!(
        "digsitethief stole from a workman after {failures} failed attempts and {unanswered} unanswered clicks"
    );
    thief.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

async fn farming_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let allotment = cache_varbit(708);
    let far = 4_000_000_000_000i64;
    write_save_with(
        &players,
        "traceone",
        "farmload",
        [3052, 3300, 0],
        &[],
        |save| {
            let (varp, start, _) = allotment;
            save["core_data"]["varp"] =
                serde_json::json!([{"index": varp.to_string(), "value": (3 << start).to_string()}]);
            save["core_data"]["timers"] = serde_json::json!({"farming:crops": {"patches": [{
            "patch-ordinal": 0, "patch-plantable-ordinal": 7, "patch-watered": false,
            "patch-diseased": false, "patch-dead": false, "patch-stage": 1, "patch-state": 7,
            "patch-nextGrowth": far, "patch-harvestAmt": 1, "patch-checkHealth": false,
            "patch-compost": 0, "patch-paidprot": true, "patch-croplives": 3}]}});
        },
    );
    let mut load = enter(address, "farmload").await;
    load.until(
        Duration::from_secs(10),
        "the allotment's varbit after the parse",
        |c| client_varbit(c, allotment) == Some(7),
    )
    .await;
    load.pump(Duration::from_secs(2)).await;
    assert_eq!(
        client_varbit(&load, allotment),
        Some(7),
        "farmload's allotment after the load's varps were sent again"
    );
    load.send(command("grow")).await;
    load.until(
        Duration::from_secs(10),
        "::grow grows the potatoes a stage",
        |c| client_varbit(c, allotment) == Some(8),
    )
    .await;
    let before = save_stamp(&players, "farmload");
    load.writer.close(1000, "logout").await.unwrap();
    let save = logout_save(&players, "farmload", before, "the grown patch", None, |s| {
        s["core_data"]["timers"]["farming:crops"]["patches"][0]["patch-state"] == 8
    })
    .await;
    let patch = &save["core_data"]["timers"]["farming:crops"]["patches"][0];
    assert_eq!(patch["patch-stage"], 2, "farmload's saved stage: {patch}");
    assert_eq!(
        patch["patch-plantable-ordinal"], 7,
        "farmload's saved potatoes"
    );
    eprintln!("farming: farmload's saved potatoes grew a stage with ::grow ({allotment:?})");

    // UseWithPatchHandler, PatchRaker and CropHarvester: a fresh player
    // rakes the Falador north-west allotment (8550) clear of weeds, plants
    // three potato seeds with the seed dibber, grows them with ::grow (the
    // growth timer runs in real time; ::grow is the original's admin
    // command) and harvests them with the spade. Grown marigolds in the
    // Falador flower patch protect the potatoes from disease, so the
    // shared random generator cannot make the crop sick.
    let said =
        |c: &Client, from: usize, line: &str| c.messages[from..].iter().any(|(_, m)| m == line);
    // A long message reaches the client split over two lines.
    let said_long = |c: &Client, from: usize, text: &str| {
        let lines: Vec<&str> = c.messages[from..].iter().map(|(_, m)| m.as_str()).collect();
        lines.join(" ").contains(text)
    };
    let amount = |c: &Client, id: i32| -> i32 {
        c.containers
            .get(&93)
            .map(|slots| {
                slots
                    .values()
                    .filter(|(item, _)| *item == id)
                    .map(|(_, n)| *n)
                    .sum()
            })
            .unwrap_or(0)
    };
    let patch = [FALADOR_ALLOTMENT_X, FALADOR_ALLOTMENT_Y];
    write_save_with(
        &players,
        "traceone",
        "farmhand",
        [patch[0], patch[1] - 2, 0],
        &[(0, 5341, 1), (1, 5343, 1), (2, 952, 1), (3, 5318, 3)],
        |save| {
            save["core_data"]["timers"] = serde_json::json!({"farming:crops": {"patches": [{
            "patch-ordinal": 14, "patch-plantable-ordinal": 0, "patch-watered": false,
            "patch-diseased": false, "patch-dead": false, "patch-stage": 4, "patch-state": 12,
            "patch-nextGrowth": far, "patch-harvestAmt": 0, "patch-checkHealth": false,
            "patch-compost": 0, "patch-paidprot": false, "patch-croplives": 3}]}});
        },
    );
    let mut hand = enter(address, "farmhand").await;
    let from = hand.messages.len();
    hand.send(use_with_scenery(5341, 0, 8550, patch[0], patch[1]))
        .await;
    hand.until_pinging(Duration::from_secs(40), "the allotment raked clear", |c| {
        client_varbit(c, allotment) == Some(3) && amount(c, 6055) == 3
    })
    .await;
    hand.pump(Duration::from_secs(2)).await;
    hand.send(use_with_scenery(5318, 3, 8550, patch[0], patch[1]))
        .await;
    hand.until_pinging(Duration::from_secs(20), "the potatoes planted", |c| {
        client_varbit(c, allotment) == Some(6)
            && amount(c, 5318) == 0
            && said(c, from, "You plant 3 potato seeds in the allotment.")
    })
    .await;
    for state in 7..=10 {
        hand.send(command("grow")).await;
        hand.until(Duration::from_secs(10), "::grow grows a stage", |c| {
            client_varbit(c, allotment) == Some(state)
        })
        .await;
    }
    let from = hand.messages.len();
    hand.send(scenery_option(HARVEST_OPTION, 8550, patch[0], patch[1]))
        .await;
    // The harvest ends when the crop's lives run out (the patch is cleared)
    // or, as the lives roll, when the inventory fills first; both are the
    // original's ends.
    hand.until_pinging(Duration::from_secs(60), "the potatoes harvested", |c| {
        (said(c, from, "The allotment is now empty.") && client_varbit(c, allotment) == Some(3))
            || (said(c, from, "You have run out of inventory space.")
                && client_varbit(c, allotment) == Some(10))
    })
    .await;
    let potatoes = amount(&hand, 1942);
    assert!(potatoes >= 1, "farmhand harvested {potatoes} potatoes");
    assert!(said(&hand, from, "You begin to harvest the allotment."));
    eprintln!(
        "farming: farmhand raked the Falador allotment, planted potatoes, grew them with ::grow and harvested {potatoes}"
    );
    hand.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // Disease and its cure: potatoes planted on the raked allotment (no
    // flower protection this time), the original's ::diseasecrops, then
    // ::grow once; "Inspect"
    // reports the disease, plant cure restores the crop (a vial back) and
    // "Inspect" reports it growing again.
    write_save_with(
        &players,
        "traceone",
        "farmcure",
        [patch[0], patch[1] - 2, 0],
        &[(0, 5341, 1), (1, 5343, 1), (2, 5318, 3), (3, 6036, 1)],
        |_| {},
    );
    let mut cure = enter(address, "farmcure").await;
    cure.send(use_with_scenery(5341, 0, 8550, patch[0], patch[1]))
        .await;
    cure.until_pinging(
        Duration::from_secs(40),
        "farmcure's allotment raked clear",
        |c| client_varbit(c, allotment) == Some(3) && amount(c, 6055) == 3,
    )
    .await;
    cure.pump(Duration::from_secs(2)).await;
    let from = cure.messages.len();
    cure.send(use_with_scenery(5318, 2, 8550, patch[0], patch[1]))
        .await;
    cure.until_pinging(
        Duration::from_secs(20),
        "farmcure's potatoes planted",
        |c| {
            client_varbit(c, allotment) == Some(6)
                && said(c, from, "You plant 3 potato seeds in the allotment.")
        },
    )
    .await;
    // ::diseasecrops sets the disease modifier and a growth time 1 ms ahead,
    // inside the timer's four-minute window, so its own run grows the crop
    // a stage (stage 0 cannot catch disease); the next ::grow diseases it (a
    // second would kill it).
    cure.send(command("diseasecrops")).await;
    cure.until(Duration::from_secs(10), "a stage grown", |c| {
        client_varbit(c, allotment) == Some(7)
    })
    .await;
    cure.send(command("grow")).await;
    cure.until(Duration::from_secs(10), "the crop diseased", |c| {
        !matches!(client_varbit(c, allotment), Some(7) | None)
    })
    .await;
    let from = cure.messages.len();
    cure.send(scenery_option(2, 8550, patch[0], patch[1])).await;
    let diseased = "This is an allotment. The soil has not been treated. The patch is diseased and needs attending to before it dies.";
    cure.until_pinging(
        Duration::from_secs(20),
        "the diseased patch inspected",
        |c| said_long(c, from, diseased),
    )
    .await;
    let from = cure.messages.len();
    cure.send(use_with_scenery(6036, 3, 8550, patch[0], patch[1]))
        .await;
    cure.until_pinging(Duration::from_secs(20), "the plant cure", |c| {
        said(c, from, "You treat the allotment with the plant cure.")
            && said(c, from, "It is restored to health.")
            && amount(c, 229) == 1
            && amount(c, 6036) == 0
    })
    .await;
    let from = cure.messages.len();
    cure.send(scenery_option(2, 8550, patch[0], patch[1])).await;
    cure.until_pinging(Duration::from_secs(20), "the cured patch inspected", |c| {
        said_long(
            c,
            from,
            "This is an allotment. The soil has not been treated. The patch has something growing in it.",
        )
    })
    .await;
    eprintln!(
        "farming: farmcure's potatoes caught disease after ::diseasecrops and plant cure restored them"
    );
    cure.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // Compost bins (UseWithBinHandler, CompostBinOptionHandler, the Compost
    // timer): fifteen weeds put in the Falador bin (7836), the bin closed
    // ("Close" is the first option of the full bin's child) and the closed
    // bin saved with its rotting time.
    let bin = cache_varbit(740);
    let (bx, by) = (FALADOR_BIN_X, FALADOR_BIN_Y);
    let weeds: Vec<(i32, i32, i32)> = (0..15).map(|slot| (slot, 6055, 1)).collect();
    write_save_with(
        &players,
        "traceone",
        "farmbin",
        [patch[0], patch[1] - 2, 0],
        &weeds,
        |_| {},
    );
    let mut fill = enter(address, "farmbin").await;
    fill.send(use_with_scenery(6055, 0, 7836, bx, by)).await;
    fill.until_pinging(Duration::from_secs(60), "fifteen weeds in the bin", |c| {
        client_varbit(c, bin) == Some(15) && amount(c, 6055) == 0
    })
    .await;
    fill.pump(Duration::from_secs(2)).await;
    let from = fill.messages.len();
    fill.send(scenery_option(1, 7836, bx, by)).await;
    fill.until_pinging(Duration::from_secs(20), "the bin closed", |c| {
        said(c, from, "You close the compost bin.")
            && said(c, from, "The contents have begun to rot.")
            && client_varbit(c, bin) == Some(0x40)
    })
    .await;
    let before = save_stamp(&players, "farmbin");
    fill.writer.close(1000, "logout").await.unwrap();
    let save = logout_save(&players, "farmbin", before, "the closed bin", None, |s| {
        s["core_data"]["timers"]["farming:compost"]["bins"][0]["binData"]["isClosed"] == true
    })
    .await;
    let data = &save["core_data"]["timers"]["farming:compost"]["bins"][0];
    assert_eq!(data["bin-ordinal"], 0, "farmbin's bin: {data}");
    assert_eq!(
        data["binData"]["items"].as_array().map(Vec::len),
        Some(15),
        "farmbin's bin items: {data}"
    );
    assert_eq!(data["binData"]["isSuper"], false, "farmbin's weeds: {data}");
    assert!(
        data["binData"]["finishTime"].as_i64().unwrap_or(0) > 0,
        "farmbin's rotting time: {data}"
    );
    eprintln!("farming: farmbin filled the Falador compost bin with weeds and closed it");
    tokio::time::sleep(Duration::from_secs(2)).await;

    // A closed bin whose rotting time has passed: the timer's first run
    // (one tick after login) finishes it, "Open" shows fifteen buckets of
    // compost, a compost potion turns it into supercompost and three
    // buckets scoop three of it out.
    write_save_with(
        &players,
        "traceone",
        "farmrot",
        [patch[0], patch[1] - 2, 0],
        &[(0, 6470, 1), (1, 1925, 1), (2, 1925, 1), (3, 1925, 1)],
        |save| {
            save["core_data"]["timers"] = serde_json::json!({"farming:compost": {"bins": [{
                "bin-ordinal": 0, "binData": {"isSuper": false, "items": vec![6055; 15],
                "finishTime": 1, "isTomato": false, "isClosed": true, "isFinished": false}}]}});
        },
    );
    let mut rot = enter(address, "farmrot").await;
    rot.until(Duration::from_secs(10), "the closed bin parsed", |c| {
        client_varbit(c, bin) == Some(0x40)
    })
    .await;
    rot.pump(Duration::from_secs(2)).await;
    let from = rot.messages.len();
    rot.send(scenery_option(1, 7836, bx, by)).await;
    rot.until_pinging(Duration::from_secs(20), "the finished bin opened", |c| {
        said(c, from, "You open the compost bin.") && client_varbit(c, bin) == Some(15)
    })
    .await;
    rot.pump(Duration::from_secs(2)).await;
    rot.send(use_with_scenery(6470, 0, 7836, bx, by)).await;
    rot.until_pinging(Duration::from_secs(20), "the compost made super", |c| {
        client_varbit(c, bin) == Some(15 + 0x20) && amount(c, 6472) == 1 && amount(c, 6470) == 0
    })
    .await;
    rot.pump(Duration::from_secs(2)).await;
    rot.send(use_with_scenery(1925, 1, 7836, bx, by)).await;
    rot.until_pinging(Duration::from_secs(30), "three buckets scooped", |c| {
        amount(c, 6034) == 3 && amount(c, 1925) == 0 && client_varbit(c, bin) == Some(14 + 0x20)
    })
    .await;
    eprintln!(
        "farming: farmrot opened a rotted bin, made supercompost with a potion and scooped three buckets"
    );
    rot.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
    farming_shed_part(address, saves).await;
    farming_pay_part(address, saves).await;
    farming_dig_part(address, saves).await;
    farming_sack_part(address, saves).await;
    farming_seed_part(address, saves).await;
    farming_stump_part(address, saves).await;
}

/// SeedlingListener and SeedlingGrowth: the saved timer's watered oak
/// seedling in the inventory becomes an oak sapling in its slot and the
/// banked watered willow seedling a willow sapling in the bank; an acorn
/// used on a plant pot (with the trowel) sows an oak seedling, the seedling
/// used on a watering can (8) waters it (the can becomes 7) and the timer
/// keeps it for five minutes.
async fn farming_seed_part(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let amount = |c: &Client, id: i32| -> i32 {
        c.containers
            .get(&93)
            .map(|slots| {
                slots
                    .values()
                    .filter(|(item, _)| *item == id)
                    .map(|(_, n)| *n)
                    .sum()
            })
            .unwrap_or(0)
    };
    let slot_of = |c: &Client, id: i32| -> i32 {
        c.containers
            .get(&93)
            .and_then(|slots| {
                slots
                    .iter()
                    .find(|(_, (item, _))| *item == id)
                    .map(|(s, _)| *s)
            })
            .unwrap_or(-1)
    };
    let said =
        |c: &Client, from: usize, line: &str| c.messages[from..].iter().any(|(_, m)| m == line);
    write_save_with(
        &players,
        "traceone",
        "farmseed",
        [3052, 3300, 0],
        &[
            (0, 5312, 1),
            (1, 5354, 1),
            (2, 5325, 1),
            (3, 5340, 1),
            (4, 5364, 1),
        ],
        |save| {
            save["core_data"]["bank"] = serde_json::json!([
                {"slot": "0", "id": "5365", "amount": "1", "charge": "1000"}]);
            save["core_data"]["timers"] = serde_json::json!({"farming:seedling": {"seedlings": [
                {"id": 5364, "ttl": 1, "sapling": 5370}, {"id": 5365, "ttl": 1, "sapling": 5371}]}});
        },
    );
    let mut seed = enter(address, "farmseed").await;
    seed.until(Duration::from_secs(20), "the saved seedling grown", |c| {
        amount(c, 5370) == 1 && amount(c, 5364) == 0 && slot_of(c, 5370) == 4
    })
    .await;
    let from = seed.messages.len();
    seed.send(use_item_on_item(5312, 0, 5354, 1)).await;
    seed.until(Duration::from_secs(20), "the acorn sown", |c| {
        amount(c, 5358) == 1
            && amount(c, 5312) == 0
            && amount(c, 5354) == 0
            && said(c, from, "You sow an acorn in the plantpot.")
            && said(c, from, "It needs watering before it will grow.")
    })
    .await;
    let slot = slot_of(&seed, 5358);
    seed.send(use_item_on_item(5358, slot, 5340, 3)).await;
    seed.until(Duration::from_secs(20), "the seedling watered", |c| {
        amount(c, 5364) == 1 && amount(c, 5358) == 0 && amount(c, 5339) == 1 && amount(c, 5340) == 0
    })
    .await;
    let before = save_stamp(&players, "farmseed");
    seed.writer.close(1000, "logout").await.unwrap();
    let save = logout_save(
        &players,
        "farmseed",
        before,
        "the watered seedling",
        None,
        |s| s["core_data"]["timers"]["farming:seedling"]["seedlings"][0]["id"] == 5364,
    )
    .await;
    let row = &save["core_data"]["timers"]["farming:seedling"]["seedlings"][0];
    assert_eq!(row["sapling"], 5370, "farmseed's saved seedling: {row}");
    let ttl = row["ttl"].as_i64().unwrap();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64;
    assert!(
        ttl > now && ttl <= now + 300_000,
        "farmseed's seedling ttl {ttl} (now {now})"
    );
    let bank = save["core_data"]["bank"].as_array().unwrap();
    let banked = |id: &str| bank.iter().any(|i| i["id"] == id);
    assert!(
        banked("5371") && !banked("5365"),
        "farmseed's bank: {bank:?}"
    );
    eprintln!(
        "farming: farmseed's saved seedlings grew in the inventory and the bank; an acorn was sown and watered"
    );
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// StumpGrowth: a saved oak stump on the Lumbridge tree patch (state 14)
/// whose time has passed grows back into the choppable oak (13).
async fn farming_stump_part(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let tree = cache_varbit(703);
    let far = 4_000_000_000_000i64;
    write_save_with(
        &players,
        "traceone",
        "farmstump",
        [3222, 3218, 0],
        &[],
        |save| {
            save["core_data"]["timers"] = serde_json::json!({
                "farming:crops": {"patches": [{
                    "patch-ordinal": 22, "patch-plantable-ordinal": 21, "patch-watered": false,
                    "patch-diseased": false, "patch-dead": false, "patch-stage": 4, "patch-state": 14,
                    "patch-nextGrowth": far, "patch-harvestAmt": 0, "patch-checkHealth": false,
                    "patch-compost": 0, "patch-paidprot": false, "patch-croplives": 3}]},
                "farming:stump": {"stumps": [{"patch": 703, "ttl": 1}]}});
        },
    );
    let mut stump = enter(address, "farmstump").await;
    stump
        .until(
            Duration::from_secs(20),
            "the oak grown back from its stump",
            |c| client_varbit(c, tree) == Some(13),
        )
        .await;
    let before = save_stamp(&players, "farmstump");
    stump.writer.close(1000, "logout").await.unwrap();
    let save = logout_save(
        &players,
        "farmstump",
        before,
        "the regrown oak",
        None,
        |s| s["core_data"]["timers"]["farming:crops"]["patches"][0]["patch-state"] == 13,
    )
    .await;
    assert!(
        save["core_data"]["timers"].get("farming:stump").is_none(),
        "farmstump's stump timer ends with its last stump: {}",
        save["core_data"]["timers"]
    );
    eprintln!("farming: farmstump's saved oak stump grew back ({tree:?})");
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The tool leprechaun at Falador (3021 at 3053, 3304): potatoes used on
/// him come back as banknotes (LeprechaunNoter); "Exchange"
/// (ToolLeprechaunHandler) opens the tool store (125) with its side tab
/// (126, ToolLeprechaunInterface's onOpen); the rake, every bucket ("all",
/// opcode 124) and the watering can are stored in saved varbits, one bucket
/// and the rake come back, an empty compost store says so; the logout save
/// holds no varp (VarpManager.save writes nothing in the pinned original).
async fn farming_shed_part(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let said =
        |c: &Client, from: usize, line: &str| c.messages[from..].iter().any(|(_, m)| m == line);
    let amount = |c: &Client, id: i32| -> i32 {
        c.containers
            .get(&93)
            .map(|slots| {
                slots
                    .values()
                    .filter(|(item, _)| *item == id)
                    .map(|(_, n)| *n)
                    .sum()
            })
            .unwrap_or(0)
    };
    let (mut shed, leprechaun) = near_npc(
        address,
        saves,
        "farmshed",
        [3053, 3302, 0],
        &[
            (0, 5341, 1),
            (1, 1942, 1),
            (2, 1942, 1),
            (3, 1942, 1),
            (4, 1925, 1),
            (5, 1925, 1),
            (6, 1925, 1),
            (7, 5340, 1),
        ],
        |_| {},
        3021,
    )
    .await;
    let rake = cache_varbit(1435);
    let buckets = cache_varbit(1441);
    let can = cache_varbit(1439);
    let from = shed.texts.len();
    shed.send(use_with_npc(1942, 1, leprechaun)).await;
    shed.until_pinging(Duration::from_secs(20), "the potatoes noted", |c| {
        amount(c, 1942) == 0
            && amount(c, 1943) == 3
            && c.texts[from..]
                .iter()
                .any(|(_, _, t)| t.contains("The leprechaun exchanges your items for banknotes."))
    })
    .await;
    shed.send(continue_option(241, 2)).await;
    shed.pump(Duration::from_secs(1)).await;
    let opened = shed.opened.len();
    shed.send(npc_option(LEPRECHAUN_EXCHANGE_OPTION, leprechaun))
        .await;
    shed.until_pinging(Duration::from_secs(20), "the tool store open", |c| {
        c.opened[opened..].iter().any(|(_, id)| *id == 125)
            && c.opened[opened..].iter().any(|(_, id)| *id == 126)
    })
    .await;
    shed.send(if_button(155, 126, 18, -1)).await;
    shed.until(Duration::from_secs(10), "the rake stored", |c| {
        amount(c, 5341) == 0 && client_varbit(c, rake) == Some(1)
    })
    .await;
    shed.send(if_button(124, 126, 24, -1)).await;
    shed.until(Duration::from_secs(10), "the buckets stored", |c| {
        amount(c, 1925) == 0 && client_varbit(c, buckets) == Some(3)
    })
    .await;
    shed.send(if_button(155, 126, 22, -1)).await;
    shed.until(Duration::from_secs(10), "the watering can stored", |c| {
        amount(c, 5340) == 0 && client_varbit(c, can) == Some(9)
    })
    .await;
    shed.send(if_button(155, 125, 39, -1)).await;
    shed.until(Duration::from_secs(10), "a bucket taken back", |c| {
        amount(c, 1925) == 1 && client_varbit(c, buckets) == Some(2)
    })
    .await;
    shed.send(if_button(155, 125, 33, -1)).await;
    shed.until(Duration::from_secs(10), "the rake taken back", |c| {
        amount(c, 5341) == 1 && client_varbit(c, rake) == Some(0)
    })
    .await;
    let from = shed.messages.len();
    shed.send(if_button(155, 125, 40, -1)).await;
    shed.until(Duration::from_secs(10), "no compost stored", |c| {
        said(c, from, "You haven't got any compost stored in here!")
    })
    .await;
    shed.send(close_interface()).await;
    shed.pump(Duration::from_secs(1)).await;
    let before = save_stamp(&players, "farmshed");
    shed.writer.close(1000, "logout").await.unwrap();
    // VarpManager.save writes nothing in the pinned original: the store's
    // "saved" varbits are not in the save file.
    let save = logout_save(&players, "farmshed", before, "the logout", None, |_| true).await;
    let varp = buckets.0;
    let stored = save["varps"].as_array().is_some_and(|rows| {
        rows.iter()
            .any(|r| r["index"].to_string().trim_matches('"') == varp.to_string())
    });
    assert!(!stored, "farmshed's save holds the store's varp {varp}");
    eprintln!(
        "farming: farmshed noted potatoes with the tool leprechaun and stored and took back tools in the shed"
    );
}

/// "Exchange" in the tool leprechaun's (3021) options.
const LEPRECHAUN_EXCHANGE_OPTION: i32 = 3;
/// DigUpPatchDialogue: a spade on growing potatoes asks "Are you sure you
/// want to dig up this patch?"; "Yes" digs and clears the patch to weeded
/// soil.
async fn farming_dig_part(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let allotment = cache_varbit(708);
    let far = 4_000_000_000_000i64;
    let patch = [FALADOR_ALLOTMENT_X, FALADOR_ALLOTMENT_Y];
    let said =
        |c: &Client, from: usize, line: &str| c.messages[from..].iter().any(|(_, m)| m == line);
    let shown = |c: &Client, from: usize, text: &str| {
        let lines: Vec<&str> = c.texts[from..].iter().map(|(_, _, t)| t.as_str()).collect();
        lines.join(" ").contains(text)
    };
    write_save_with(
        &players,
        "traceone",
        "farmdig",
        [patch[0], patch[1] - 2, 0],
        &[(0, 952, 1)],
        |save| {
            save["core_data"]["timers"] = serde_json::json!({"farming:crops": {"patches": [{
            "patch-ordinal": 0, "patch-plantable-ordinal": 7, "patch-watered": false,
            "patch-diseased": false, "patch-dead": false, "patch-stage": 1, "patch-state": 7,
            "patch-nextGrowth": far, "patch-harvestAmt": 0, "patch-checkHealth": false,
            "patch-compost": 0, "patch-paidprot": false, "patch-croplives": 3}]}});
        },
    );
    let mut dig = enter(address, "farmdig").await;
    dig.until(Duration::from_secs(10), "the growing potatoes", |c| {
        client_varbit(c, allotment) == Some(7)
    })
    .await;
    let from = dig.texts.len();
    dig.send(use_with_scenery(952, 0, 8550, patch[0], patch[1]))
        .await;
    dig.until_pinging(Duration::from_secs(30), "the dig-up question", |c| {
        shown(c, from, "Are you sure you want to dig up this patch?")
            && shown(c, from, "Yes, I want to clear it for new crops.")
    })
    .await;
    let from = dig.messages.len();
    dig.send(continue_option(228, 2)).await;
    dig.until_pinging(Duration::from_secs(30), "the patch dug up", |c| {
        said(c, from, "You start digging the farming patch...")
            && said(
                c,
                from,
                "You have successfully cleared this patch for new crops.",
            )
            && client_varbit(c, allotment) == Some(3)
    })
    .await;
    eprintln!("farming: farmdig dug up the growing potatoes with a spade");
    dig.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// SackBasketOptionHandler: "Fill" on an empty sack takes the four potatoes
/// into a sack of potatoes (4), "Remove-one" takes one back out, "Empty"
/// gives the rest and the empty sack back.
async fn farming_sack_part(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let amount = |c: &Client, id: i32| -> i32 {
        c.containers
            .get(&93)
            .map(|slots| {
                slots
                    .values()
                    .filter(|(item, _)| *item == id)
                    .map(|(_, n)| *n)
                    .sum()
            })
            .unwrap_or(0)
    };
    let slot_of = |c: &Client, id: i32| -> i32 {
        c.containers
            .get(&93)
            .and_then(|slots| {
                slots
                    .iter()
                    .find(|(_, (item, _))| *item == id)
                    .map(|(s, _)| *s)
            })
            .unwrap_or(-1)
    };
    write_save_with(
        &players,
        "traceone",
        "farmsack",
        [3052, 3300, 0],
        &[
            (0, 5418, 1),
            (1, 1942, 1),
            (2, 1942, 1),
            (3, 1942, 1),
            (4, 1942, 1),
        ],
        |_| {},
    );
    let mut sack = enter(address, "farmsack").await;
    sack.pump(Duration::from_secs(2)).await;
    let slot = slot_of(&sack, 5418);
    sack.send(item_option1(5418, slot)).await;
    sack.until(Duration::from_secs(20), "the sack filled", |c| {
        amount(c, 5426) == 1 && amount(c, 1942) == 0 && amount(c, 5418) == 0
    })
    .await;
    let slot = slot_of(&sack, 5426);
    sack.send(item_option2(5426, slot)).await;
    sack.until(Duration::from_secs(20), "one potato taken out", |c| {
        amount(c, 5424) == 1 && amount(c, 1942) == 1
    })
    .await;
    let slot = slot_of(&sack, 5424);
    sack.send(item_option3(5424, slot)).await;
    sack.until(Duration::from_secs(20), "the sack emptied", |c| {
        amount(c, 5418) == 1 && amount(c, 1942) == 4 && amount(c, 5424) == 0
    })
    .await;
    eprintln!("farming: farmsack filled a sack with potatoes, took one out and emptied it");
    sack.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// Elstan's (2323) "Pay (north-west)" in its definition.
const ELSTAN_PAY_NW_OPTION: i32 = 3;

/// The farmers' protection: Elstan's "Pay (north-west)" on growing
/// potatoes (FarmerPayOptionHandler, FarmerPayOptionDialogue's quick pay),
/// "Yes" takes the two buckets of compost and protects the patch; paying
/// again is refused, and the save holds the paid protection.
async fn farming_pay_part(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let far = 4_000_000_000_000i64;
    let amount = |c: &Client, id: i32| -> i32 {
        c.containers
            .get(&93)
            .map(|slots| {
                slots
                    .values()
                    .filter(|(item, _)| *item == id)
                    .map(|(_, n)| *n)
                    .sum()
            })
            .unwrap_or(0)
    };
    let shown = |c: &Client, from: usize, text: &str| {
        let lines: Vec<&str> = c.texts[from..].iter().map(|(_, _, t)| t.as_str()).collect();
        lines.join(" ").contains(text)
    };
    let (mut pay, elstan) = near_npc(
        address,
        saves,
        "farmpay",
        [3052, 3304, 0],
        &[(0, 6032, 1), (1, 6032, 1)],
        |save| {
            save["core_data"]["timers"] = serde_json::json!({"farming:crops": {"patches": [{
            "patch-ordinal": 0, "patch-plantable-ordinal": 7, "patch-watered": false,
            "patch-diseased": false, "patch-dead": false, "patch-stage": 1, "patch-state": 7,
            "patch-nextGrowth": far, "patch-harvestAmt": 0, "patch-checkHealth": false,
            "patch-compost": 0, "patch-paidprot": false, "patch-croplives": 3}]}});
        },
        2323,
    )
    .await;
    let from = pay.texts.len();
    pay.send(npc_option(ELSTAN_PAY_NW_OPTION, elstan)).await;
    pay.until_pinging(Duration::from_secs(30), "the payment offered", |c| {
        shown(c, from, "Pay 2 buckets of compost?")
    })
    .await;
    let from = pay.texts.len();
    pay.send(continue_option(228, 2)).await;
    pay.until_pinging(Duration::from_secs(20), "the protection paid", |c| {
        amount(c, 6032) == 0 && shown(c, from, "those crops grow for you.")
    })
    .await;
    pay.send(close_interface()).await;
    pay.pump(Duration::from_secs(1)).await;
    let from = pay.texts.len();
    pay.send(npc_option(ELSTAN_PAY_NW_OPTION, elstan)).await;
    pay.until_pinging(Duration::from_secs(30), "the second payment refused", |c| {
        shown(c, from, "I'm already looking after that patch for you.")
    })
    .await;
    pay.send(close_interface()).await;
    pay.pump(Duration::from_secs(1)).await;
    let before = save_stamp(&players, "farmpay");
    pay.writer.close(1000, "logout").await.unwrap();
    let save = logout_save(
        &players,
        "farmpay",
        before,
        "the paid protection",
        None,
        |s| s["core_data"]["timers"]["farming:crops"]["patches"][0]["patch-paidprot"] == true,
    )
    .await;
    assert_eq!(
        save["core_data"]["timers"]["farming:crops"]["patches"][0]["patch-ordinal"],
        0
    );
    eprintln!("farming: farmpay paid Elstan two buckets of compost to protect the potatoes");
}

/// The Falador compost bin (7836).
const FALADOR_BIN_X: i32 = 3056;
const FALADOR_BIN_Y: i32 = 3312;

/// The Falador north-west allotment's scenery (8550) and the option of its
/// grown potatoes' child that is "Harvest".
const FALADOR_ALLOTMENT_X: i32 = 3050;
const FALADOR_ALLOTMENT_Y: i32 = 3307;
const HARVEST_OPTION: i32 = 1;

/// The slayer skill (world/slayer, live/slayer.rs; docs/slayer.md), as a
/// player plays it. Each part is a fresh character from traceone's save.
async fn slayer_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    slayer_save_part(address, saves).await;
    slayer_kill_part(address, saves).await;
    slayer_next_task_part(address, saves).await;
    slayer_gem_part(address, saves).await;
    slayer_rewards_part(address, saves).await;
}

/// SlayerRewardPlugin (slayer::rewards, live/slayer.rs): a character who
/// meets Smoking Kills' requirements (every skill 99, The Restless Ghost and
/// Gertrude's Cat complete, 18 quest points) with
/// 500 Slayer points takes Turael's "Rewards" (SlayerMasterPlugin): the buy
/// tab opens with its points text; 10,000 Slayer experience costs 400; the
/// assignment tab's cancel costs 30 and clears the task; a second purchase
/// of the experience is refused for want of points; the save keeps the
/// points left.
async fn slayer_rewards_part(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    // Master TURAEL (0), task GOBLINS (37), 12 left; 500 points.
    let task_flags = (37 << 4) | (12 << 11);
    let reward_flags = 500 << 15;
    write_save_with(
        &players,
        "traceone",
        "slayerbuy",
        [2931, 3533, 0],
        &[],
        |save| {
            for skill in 0..24 {
                save["skills"][skill]["static"] = Value::String("99".into());
                save["skills"][skill]["dynamic"] = Value::String("99".into());
                save["skills"][skill]["experience"] = Value::String("13034431.0".into());
            }
            // Smoking Kills' registered prerequisites, The Restless Ghost
            // (25) and Gertrude's Cat (67), complete; with Goblin Diplomacy
            // (20), The Grand Tree (71) and Merlin's Crystal (87) the stages
            // sync to 18 quest points, above the 12 the cumulative
            // requirements ask for.
            save["quests"]["questStages"] = serde_json::json!([
                {"questId": "25", "questStage": "100"},
                {"questId": "67", "questStage": "100"},
                {"questId": "20", "questStage": "100"},
                {"questId": "71", "questStage": "100"},
                {"questId": "87", "questStage": "100"},
            ]);
            save["quests"]["points"] = Value::String("18".into());
            // Before the tutorial is complete addExperience caps a skill at
            // 175 experience.
            save.as_object_mut()
                .unwrap()
                .entry("attributes")
                .or_insert_with(|| Value::Array(vec![]))
                .as_array_mut()
                .unwrap()
                .push(
                    serde_json::json!({"key": "tutorial:complete", "type": "bool", "value": true}),
                );
            save["slayer"] = serde_json::json!({
                "taskStreak": "0", "totalTasks": "5", "equipmentFlags": 0,
                "taskFlags": task_flags, "rewardFlags": reward_flags,
            });
        },
    );
    let (code, one) = Client::login(address, "slayerbuy").await;
    assert_eq!(code, 2, "slayerbuy's login");
    let mut one = one.unwrap();
    // tutorial:complete: the welcome screen (378) first; its play button.
    one.until(Duration::from_secs(10), "slayerbuy's lobby", |c| {
        c.base.is_some() && c.frames.iter().any(|f| f.opcode == 164)
    })
    .await;
    one.send(button(378, 140)).await;
    one.until(Duration::from_secs(10), "slayerbuy's rebuild", |c| {
        c.base.is_some() && !c.updates.is_empty() && !c.npcs.actors.is_empty()
    })
    .await;
    one.until(Duration::from_secs(15), "Turael in view", |c| {
        c.npcs.actors.values().any(|n| n.type_id == 8273)
    })
    .await;
    let text_at = |c: &Client, from: usize, interface: i32, child: i32| {
        c.texts[from..]
            .iter()
            .rev()
            .find(|(_, at, _)| *at == (interface << 16) | child)
            .map(|(_, _, t)| t.clone())
    };
    let from = one.texts.len();
    let opened = one.opened.len();
    let said = one.messages.len();
    // Turael's options: Talk-to, Get-task, Trade, Rewards (the fifth slot).
    npc_action_until(
        &mut one,
        "slayerbuy: Turael's Rewards",
        |c| {
            c.npcs
                .actors
                .iter()
                .find(|(_, n)| n.type_id == 8273)
                .map(|(i, _)| *i as i32)
        },
        |index| npc_option(5, index),
        |c| {
            c.opened[opened..].iter().any(|(_, id)| *id == 164)
                || c.messages[said..]
                    .iter()
                    .any(|(_, m)| m.contains("to access"))
        },
    )
    .await;
    assert!(
        one.opened[opened..].iter().any(|(_, id)| *id == 164),
        "slayerbuy: the buy tab; messages {:?}",
        &one.messages[said..]
    );
    one.until(Duration::from_secs(5), "the buy tab's points", |c| {
        text_at(c, from, 164, 20).as_deref() == Some("   500")
    })
    .await;
    let xp_before = one.skills.get(&18).map_or(0, |s| s.1);
    let from = one.texts.len();
    one.send(button(164, 24)).await;
    one.until_pinging(Duration::from_secs(10), "400 points spent", |c| {
        text_at(c, from, 164, 20).as_deref() == Some("   100")
    })
    .await;
    one.until(Duration::from_secs(5), "the Slayer experience", |c| {
        c.skills.get(&18).is_some_and(|s| s.1 > xp_before)
    })
    .await;
    // The assignment tab, then the cancel (30 points).
    let (from, opened) = (one.texts.len(), one.opened.len());
    one.send(button(164, 17)).await;
    one.until_pinging(Duration::from_secs(10), "the assignment tab", |c| {
        c.opened[opened..].iter().any(|(_, id)| *id == 161)
            && text_at(c, from, 161, 19).as_deref() == Some("   100")
    })
    .await;
    let from = one.messages.len();
    one.send(button(161, 23)).await;
    let cancelled = "You have canceled your current task.";
    one.until_pinging(Duration::from_secs(10), cancelled, |c| {
        c.messages[from..].iter().any(|(_, m)| m == cancelled)
    })
    .await;
    // Back to the buy tab: 70 points are not enough for 400.
    one.send(button(161, 15)).await;
    one.until_pinging(Duration::from_secs(10), "the buy tab again", |c| {
        c.opened.last().is_some_and(|(_, id)| *id == 164)
    })
    .await;
    let from = one.messages.len();
    one.send(button(164, 32)).await;
    let refused = "You need 400 slayer points in order to purchase this reward.";
    one.until_pinging(Duration::from_secs(10), refused, |c| {
        c.messages[from..].iter().any(|(_, m)| m == refused)
    })
    .await;
    eprintln!("slayerbuy: 500 points -> experience (100) -> cancel (70) -> refused");
    let before = save_stamp(&players, "slayerbuy");
    one.writer.close(1000, "logout").await.unwrap();
    let save = logout_save(
        &players,
        "slayerbuy",
        before,
        "the slayer section",
        None,
        |s| s.get("slayer").is_some(),
    )
    .await;
    let slayer = &save["slayer"];
    let flags = slayer["rewardFlags"].as_i64().unwrap();
    assert_eq!((flags >> 15) & 0xFFFF, 70, "the points left: {slayer}");
    let task = slayer["taskFlags"].as_i64().unwrap();
    assert_eq!((task >> 11) & 0xFF, 0, "the task cancelled: {slayer}");
}

/// EnchantedGemListener's "activate" (global_items2, live/items/everyday.rs):
/// a character holding Turael's task of 9 birds activates the gem; Turael
/// (found in the world: getSlayerMaster's findNPC) greets it by name, offers
/// the five first-run topics, answers "How am I doing so far?" from the
/// player's manager (the count, and the task varp 2502), "Where are you?"
/// and "Got any tips for me?" with the task's tip; "That's all thanks."
/// ends the conversation.
async fn slayer_gem_part(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    // Master TURAEL (0), task BIRDS (7), 9 left.
    let task_flags = (7 << 4) | (9 << 11);
    write_save_with(
        &players,
        "traceone",
        "slayergem",
        [2931, 3533, 0],
        &[(0, 4155, 1)],
        |save| {
            save["slayer"] = serde_json::json!({
                "taskStreak": "0", "totalTasks": "0", "equipmentFlags": 0,
                "taskFlags": task_flags, "rewardFlags": 0,
            });
        },
    );
    let mut one = enter(address, "slayergem").await;
    one.until(Duration::from_secs(15), "the rebuild", |c| c.base.is_some())
        .await;
    let from = one.texts.len();
    one.send(item_option1(4155, 0)).await;
    let hello = "Hello there slayergem, what can I help you with?";
    one.until_pinging(Duration::from_secs(20), hello, |c| {
        c.texts[from..].iter().any(|(_, _, t)| t.contains(hello))
    })
    .await;
    converse(&mut one, 0, Press::Next, "How am I doing so far?", 234).await;
    for topic in [
        "Who are you?",
        "Where are you?",
        "Got any tips for me?",
        "Nothing really.",
    ] {
        assert!(
            one.texts[from..].iter().any(|(_, _, t)| t == topic),
            "slayergem: the topic {topic:?} is offered"
        );
    }
    let pick = Press::Pick("How am I doing so far?");
    converse(&mut one, 0, pick, "How am I doing so far?", 64).await;
    let said = one.texts.len();
    converse(
        &mut one,
        0,
        Press::Next,
        "You're currently assigned to kill birds;",
        242,
    )
    .await;
    let answer = said_since(&one, said).join(" ");
    assert!(
        answer.contains("You're currently assigned to kill birds; only 9 more to go."),
        "slayergem: the task answer {answer:?}"
    );
    one.until(Duration::from_secs(5), "the task varp", |c| {
        varps(c)
            .iter()
            .rev()
            .find(|(_, v, _)| *v == 2502)
            .is_some_and(|(_, _, value)| *value == task_flags >> 4)
    })
    .await;
    // Back at the topics: no longer the first run.
    converse(&mut one, 0, Press::Next, "That's all thanks.", 234).await;
    converse(
        &mut one,
        0,
        Press::Pick("Where are you?"),
        "Where are you?",
        64,
    )
    .await;
    converse(&mut one, 0, Press::Next, "You'll find me in Taverley", 242).await;
    converse(&mut one, 0, Press::Next, "Got any tips for me?", 234).await;
    converse(
        &mut one,
        0,
        Press::Pick("Got any tips for me?"),
        "Got any tips for me?",
        64,
    )
    .await;
    converse(
        &mut one,
        0,
        Press::Next,
        "Birds aren't the most intelligent of creatures, but",
        242,
    )
    .await;
    converse(&mut one, 0, Press::Next, "Great, thanks!", 64).await;
    converse(&mut one, 0, Press::Next, "That's all thanks.", 234).await;
    converse(
        &mut one,
        0,
        Press::Pick("That's all thanks."),
        "That's all thanks.",
        64,
    )
    .await;
    eprintln!("slayergem: the gem answers from Turael and the player's task");
    conversation_ends(one).await;
}

/// The slayer package's combat (slayer::combat, live/slayer.rs): the
/// banshees of the Slayer Tower with and without earmuffs, the Slayer level
/// a banshee asks, and a gargoyle finished with a rock hammer.
async fn slayer_combat_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    slayer_level_part(address, saves).await;
    banshee_part(address, saves, false).await;
    banshee_part(address, saves, true).await;
    gargoyle_hammer_part(address, saves).await;
}

/// A fighter's save: attack, defence, strength and hitpoints at `level`,
/// Slayer at `slayer` (levels set by hand, experience low: the tutorial cap).
fn slayer_fighter(
    players: &std::path::Path,
    name: &str,
    at: [i32; 3],
    inventory: &[(i32, i32, i32)],
    level: i32,
    slayer: i32,
) {
    write_save_with(players, "traceone", name, at, inventory, |save| {
        for (skill, value) in [(0, level), (1, level), (2, level), (3, level), (18, slayer)] {
            save["skills"][skill]["static"] = Value::String(value.to_string());
            save["skills"][skill]["dynamic"] = Value::String(value.to_string());
        }
    });
}

/// `NPC.isAttackable`: a character with Slayer 1 attacks a banshee (Slayer
/// 15) and is told it needs a higher level.
async fn slayer_level_part(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    slayer_fighter(&players, "slayerlow", [3436, 3558, 0], &[], 60, 1);
    let mut one = enter(address, "slayerlow").await;
    one.until(Duration::from_secs(10), "slayerlow's banshees", |c| {
        c.npcs.actors.values().any(|n| n.type_id == 1612)
    })
    .await;
    let (index, _) = nearest_npcs(&one, &[1612])[0];
    one.send(frame(3, &[&la16(index as i32)])).await;
    let line = "You need a higher slayer level to know how to wound this monster.";
    one.until_pinging(Duration::from_secs(20), line, |c| {
        c.messages.iter().any(|(_, m)| m == line)
    })
    .await;
    eprintln!("slayerlow: a banshee asks for a higher Slayer level");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// BansheeNPC: a character with Slayer 15 fights a banshee. Without
/// earmuffs its stats are drained by the scream (attack 60 -> 30 or lower);
/// with earmuffs (wielded from the inventory: EquipHandler's
/// SlayerEquipmentFlags.updateFlags) its attack stays 60 through a fight in
/// which its hits land.
async fn banshee_part(address: std::net::SocketAddr, saves: &std::path::Path, muffs: bool) {
    let players = saves.join("players");
    let name = if muffs { "bansheemuffs" } else { "bansheebare" };
    let inventory: &[(i32, i32, i32)] = if muffs { &[(0, 4166, 1)] } else { &[] };
    slayer_fighter(&players, name, [3436, 3558, 0], inventory, 60, 15);
    let mut one = enter(address, name).await;
    if muffs {
        one.send(item_option2(4166, 0)).await;
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
    one.until(Duration::from_secs(10), "the banshees", |c| {
        c.npcs.actors.values().any(|n| n.type_id == 1612)
    })
    .await;
    let attack = |c: &Client| c.skills.get(&0).map(|s| s.0).unwrap_or(-1);
    let (index, _) = nearest_npcs(&one, &[1612])[0];
    let hits_from = one.npc_hits.len();
    let messages_from = one.messages.len();
    one.send(frame(3, &[&la16(index as i32)])).await;
    if muffs {
        // A minute of fighting: the player's hits land, the attack level stays.
        let end = Instant::now() + Duration::from_secs(60);
        let mut ping = Instant::now();
        while Instant::now() < end
            && !one.npc_hits[hits_from..]
                .iter()
                .any(|(i, damage, _)| *i == index && *damage > 0)
        {
            one.pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
        }
        assert!(
            one.npc_hits[hits_from..]
                .iter()
                .any(|(i, damage, _)| *i == index && *damage > 0),
            "bansheemuffs: no hit on the banshee landed"
        );
        let end = Instant::now() + Duration::from_secs(15);
        while Instant::now() < end {
            one.pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
        }
        assert_eq!(
            attack(&one),
            60,
            "bansheemuffs: the earmuffs keep the attack level"
        );
        eprintln!("bansheemuffs: the hits land and the attack level stays 60");
    } else {
        one.until_pinging(Duration::from_secs(60), "the banshee's scream", |c| {
            attack(c) < 60
        })
        .await;
        let drained = attack(&one);
        assert!(drained <= 30, "bansheebare: the attack level is {drained}");
        // BansheeNPC.onImpact neutralizes the state's hits after the
        // impact handler took them (CombatPulse: impact, then onImpact), so
        // they land; it only skips the banshee's heal.
        let landed: Vec<i32> = one.npc_hits[hits_from..]
            .iter()
            .filter(|(i, _, _)| *i == index)
            .map(|(_, damage, _)| *damage)
            .collect();
        eprintln!("bansheebare: the scream drains attack 60 -> {drained}; hits {landed:?}");
    }
    assert!(
        !one.messages[messages_from..]
            .iter()
            .any(|(_, m)| m.contains("higher slayer level")),
        "{name}: Slayer 15 is enough for a banshee"
    );
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// GargoyleNPC: a character with Slayer 75 and a whip fights a gargoyle on
/// the Slayer Tower's top floor. The rock hammer on a healthy gargoyle does
/// nothing; no blow takes its last lifepoint (checkImpact: it is still in
/// view after 95 damage and more swings); once it is at 10 lifepoints or
/// fewer the hammer cracks it apart.
async fn gargoyle_hammer_part(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    slayer_fighter(
        &players,
        "gargoyleone",
        [3441, 3537, 2],
        &[(0, 4162, 1), (1, 4151, 1)],
        99,
        75,
    );
    let mut one = enter(address, "gargoyleone").await;
    one.send(item_option2(4151, 1)).await;
    tokio::time::sleep(Duration::from_secs(2)).await;
    one.until(Duration::from_secs(10), "the gargoyles", |c| {
        c.npcs.actors.values().any(|n| n.type_id == 1610)
    })
    .await;
    let (index, _) = nearest_npcs(&one, &[1610])[0];
    let weak = "The gargoyle isn't weak enough to be harmed by the hammer.";
    let cracks = "The gargoyle cracks apart.";
    let from = one.messages.len();
    one.send(use_with_npc(4162, 0, index as i32)).await;
    one.until_pinging(Duration::from_secs(20), weak, |c| {
        c.messages[from..].iter().any(|(_, m)| m == weak)
    })
    .await;
    eprintln!("gargoyleone: the hammer on a healthy gargoyle: {weak}");
    // Fight it down: 105 lifepoints, and no hit takes the last one.
    let hits_from = one.npc_hits.len();
    one.send(frame(3, &[&la16(index as i32)])).await;
    let dealt = |c: &Client| -> i32 {
        c.npc_hits[hits_from..]
            .iter()
            .filter(|(i, _, _)| *i == index)
            .map(|(_, d, _)| *d)
            .sum()
    };
    let mut ping = Instant::now();
    let end = Instant::now() + Duration::from_secs(240);
    while dealt(&one) < 95 {
        assert!(
            Instant::now() < end,
            "gargoyleone: dealt only {}",
            dealt(&one)
        );
        one.pump_pinging(&mut ping, Duration::from_millis(200))
            .await;
    }
    // A few more swings: the gargoyle stays alive at 1 lifepoint or more.
    let end = Instant::now() + Duration::from_secs(8);
    while Instant::now() < end {
        one.pump_pinging(&mut ping, Duration::from_millis(200))
            .await;
    }
    // The gargoyle regains lifepoints over the fight (its restore timer), so
    // the damage may pass 105; it is still standing.
    let total = dealt(&one);
    assert!(
        one.npcs.actors.contains_key(&index),
        "gargoyleone: the gargoyle died of a blow"
    );
    let from = one.messages.len();
    one.send(use_with_npc(4162, 0, index as i32)).await;
    one.until_pinging(Duration::from_secs(20), cracks, |c| {
        c.messages[from..].iter().any(|(_, m)| m == cracks)
    })
    .await;
    eprintln!("gargoyleone: {total} damage dealt, then: {cracks}");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The kill hook: a character holding Turael's task of 2 birds (task 7)
/// kills two chickens by Lumbridge; each kill sends the task varp (2502,
/// the task flags above bit 4: the task, and the count at bit 7) with the
/// count one lower and Slayer experience; the second completes the task
/// with Turael's two messages, and the save holds the count 0, a streak and
/// a total of 1.
async fn slayer_kill_part(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    // Master TURAEL (0), task BIRDS (7), 2 left.
    let task_flags = (7 << 4) | (2 << 11);
    write_save_with(
        &players,
        "traceone",
        "slayerkill",
        [3232, 3294, 0],
        &[],
        |save| {
            for skill in [0, 2] {
                save["skills"][skill]["static"] = Value::String("40".into());
                save["skills"][skill]["dynamic"] = Value::String("40".into());
                save["skills"][skill]["experience"] = Value::String("37224.0".into());
            }
            save["slayer"] = serde_json::json!({
                "taskStreak": "0", "totalTasks": "0", "equipmentFlags": 0,
                "taskFlags": task_flags, "rewardFlags": 0,
            });
        },
    );
    let mut one = enter(address, "slayerkill").await;
    one.until(Duration::from_secs(10), "slayerkill's NPCs", |c| {
        !c.npcs.actors.is_empty()
    })
    .await;
    let wire = |f: &Frame| {
        let mut wire = vec![];
        f.write(Direction::ServerToClient, None, &mut wire).unwrap();
        wire
    };
    let slayer_xp = |c: &Client| c.skills.get(&18).map(|s| s.1).unwrap_or(0);
    for left in [1, 0] {
        let varp = {
            let mut w = vec![];
            updates::varp(2502, 7 | (left << 7))
                .write(Direction::ServerToClient, None, &mut w)
                .unwrap();
            w
        };
        let xp_before = slayer_xp(&one);
        let from = one.frames.len();
        attack_nearest(&mut one, &[41, 1017], "chicken").await;
        let end = Instant::now() + Duration::from_secs(90);
        let mut ping = Instant::now();
        while !one.frames[from..].iter().any(|f| wire(f) == varp) {
            assert!(
                Instant::now() < end,
                "slayerkill: no task varp with {left} left"
            );
            one.pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
        }
        one.until(Duration::from_secs(10), "the Slayer experience", |c| {
            slayer_xp(c) > xp_before
        })
        .await;
        eprintln!(
            "slayerkill: a chicken died; varp 2502 = {}, {left} left; Slayer experience {xp_before} -> {}",
            7 | (left << 7),
            slayer_xp(&one)
        );
    }
    for line in [
        "You've completed your task; Tasks from Turael do not award points.",
        "Return to a Slayer master.",
    ] {
        one.until(Duration::from_secs(10), line, |c| {
            c.messages.iter().any(|(_, m)| m == line)
        })
        .await;
    }
    eprintln!("slayerkill: the task is complete with Turael's messages");
    let before = save_stamp(&players, "slayerkill");
    one.writer.close(1000, "logout").await.unwrap();
    let save = logout_save(
        &players,
        "slayerkill",
        before,
        "the slayer section",
        None,
        |s| s.get("slayer").is_some(),
    )
    .await;
    let section = &save["slayer"];
    assert_eq!(section["taskFlags"], serde_json::json!(7 << 4), "{section}");
    assert_eq!(section["taskStreak"], serde_json::json!("1"), "{section}");
    assert_eq!(section["totalTasks"], serde_json::json!("1"), "{section}");
    eprintln!("slayerkill's saved slayer section: {section}");
}

/// Another assignment: the character who completed Turael's task asks him
/// for another and is given one (the world's generator draws it), then
/// answers "Okay, great!" to the offer of tips.
async fn slayer_next_task_part(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    write_save_with(
        &players,
        "traceone",
        "slayernext",
        [2931, 3533, 0],
        &[],
        |save| {
            save["slayer"] = serde_json::json!({
                "taskStreak": "1", "totalTasks": "1", "equipmentFlags": 0,
                "taskFlags": 7 << 4, "rewardFlags": 0,
            });
        },
    );
    let mut one = enter(address, "slayernext").await;
    let turael = 8273;
    talk_to_any(
        &mut one,
        &[turael],
        "'Ello, and what are you after, then?",
        241,
    )
    .await;
    converse(
        &mut one,
        turael,
        Press::Next,
        "I need another assignment.",
        230,
    )
    .await;
    let pick = Press::Pick("I need another assignment.");
    converse(&mut one, turael, pick, "I need another assignment.", 64).await;
    let from = one.texts.len();
    // The first line is wider than the chatbox: the live world's line wrap
    // (the owner's difference) moves its last word to the second line.
    let new_task = "Excellent, you're doing great. Your new task is to";
    converse(&mut one, turael, Press::Next, new_task, 242).await;
    let said: Vec<String> = one.texts[from..].iter().map(|t| t.2.clone()).collect();
    eprintln!("slayernext: Turael says {said:?}");
    converse(&mut one, turael, Press::Next, "Got any tips for me?", 228).await;
    let pick = Press::Pick("Okay, great!");
    converse(&mut one, turael, pick, "Okay, great!", 64).await;
    let before = save_stamp(&players, "slayernext");
    one.writer.close(1000, "logout").await.unwrap();
    let save = logout_save(
        &players,
        "slayernext",
        before,
        "the slayer section",
        None,
        |s| s.get("slayer").is_some(),
    )
    .await;
    let flags = save["slayer"]["taskFlags"].as_i64().unwrap();
    let amount = (flags >> 11) & 0xff;
    assert!(amount > 0, "a new task with a count: {flags}");
    eprintln!(
        "slayernext: the new task {} x {amount}",
        (flags >> 4) & 0x7f
    );
}

/// The `slayer` section of the save: a character whose file holds a task
/// (12 goblins from Turael), a streak, a total, reward flags and removed
/// tasks logs in and out, and SlayerManager.savePlayer writes the section
/// back as parsePlayer read it (the flag words as numbers, the counters as
/// texts). A file without the section (written before the port) loads
/// with a fresh manager and is saved with one.
async fn slayer_save_part(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    // Master TURAEL (0), task GOBLINS (37), 12 left, can earn points.
    let task_flags = (37 << 4) | (12 << 11) | (1 << 20);
    let reward_flags = (321 << 15) | 0b101;
    write_save_with(
        &players,
        "traceone",
        "slayersave",
        [2931, 3533, 0],
        &[],
        |save| {
            save["slayer"] = serde_json::json!({
                "taskStreak": "7", "totalTasks": "9", "equipmentFlags": 0,
                "taskFlags": task_flags, "rewardFlags": reward_flags,
                "removedTasks": ["3", "11"],
            });
        },
    );
    let mut one = enter(address, "slayersave").await;
    let before = save_stamp(&players, "slayersave");
    one.writer.close(1000, "logout").await.unwrap();
    let save = logout_save(
        &players,
        "slayersave",
        before,
        "the slayer section",
        None,
        |s| s.get("slayer").is_some(),
    )
    .await;
    let slayer = &save["slayer"];
    assert_eq!(slayer["taskFlags"], task_flags, "the task flags: {slayer}");
    assert_eq!(
        slayer["rewardFlags"], reward_flags,
        "the reward flags: {slayer}"
    );
    assert_eq!(slayer["equipmentFlags"], 0, "the equipment flags: {slayer}");
    assert_eq!(slayer["taskStreak"], "7", "the streak: {slayer}");
    assert_eq!(slayer["totalTasks"], "9", "the total: {slayer}");
    assert_eq!(slayer["removedTasks"], serde_json::json!(["3", "11"]));
    eprintln!("slayersave's slayer section survived a login and logout: {slayer}");

    write_save_with(
        &players,
        "traceone",
        "slayerold",
        [2931, 3533, 0],
        &[],
        |save| {
            save.as_object_mut().unwrap().remove("slayer");
        },
    );
    let mut old = enter(address, "slayerold").await;
    let before = save_stamp(&players, "slayerold");
    old.writer.close(1000, "logout").await.unwrap();
    let save = logout_save(
        &players,
        "slayerold",
        before,
        "a new slayer section",
        None,
        |s| s.get("slayer").is_some(),
    )
    .await;
    assert_eq!(
        save["slayer"],
        serde_json::json!({"taskStreak": "0", "totalTasks": "0", "equipmentFlags": 0,
            "taskFlags": 0, "rewardFlags": 0}),
        "a file without the section gets a fresh manager's"
    );
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// A player-owned house (docs/construction.md): a character buys the
/// starter house from the Varrock estate agent (4247), is moved by its save
/// to Rimmington and enters through the house portal (15478 at 2951,
/// 3222: PortalOptionPlugin, the "con:portal" dialogue's "Go to your
/// house"). The house is a dynamic region built from the saved rooms
/// (BuildDynamicScene, 214): the player stands in a copy of the basic wood
/// style's garden chunk (232, 633), behind the load interface (399), with
/// varps 261 (building mode) and 262 (rooms). The settings tab's House
/// button (261:8) opens the house options (398), whose building mode
/// button (14) rebuilds the house with varp 261 = 1. In building mode a
/// garden plant is built through the build interface (396) and removed
/// through RemoveDialogue (docs/construction.md), and Leave House (13)
/// returns to the portal's exit (2953, 3224).
async fn house_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let name = "housebuyer";
    let (mut one, npc) = near_npc(
        address,
        saves,
        name,
        [3240, 3476, 0],
        &[(0, 995, 1500)],
        |_| {},
        4247,
    )
    .await;
    talk_to_any(&mut one, &[4247], "Housing Agency! What", 242).await;
    for (press, expect, chatbox) in [
        (Press::Next, "How can I get a house?", 228),
        (
            Press::Pick("How can I get a house?"),
            "How can I get a house?",
            64,
        ),
        (
            Press::Next,
            "I can sell you a starting house in Rimmington for",
            244,
        ),
        (Press::Next, "Do you want to buy a starter house?", 241),
        (Press::Next, "Yes please!", 228),
        (Press::Pick("Yes please!"), "Yes please!", 64),
        (
            Press::Next,
            "Thank you. Go through the Rimmington house portal",
            243,
        ),
    ] {
        converse(&mut one, npc, press, expect, chatbox).await;
    }
    let before = save_stamp(&players, name);
    one.writer.close(1000, "logout").await.unwrap();
    logout_save(&players, name, before, "the bought house", None, |s| {
        s["houseData"]["location"] == "1"
    })
    .await;
    // A login and logout that never touch the house keep it: the save view
    // starts as the loaded manager.
    let mut one = enter(address, name).await;
    let before = save_stamp(&players, name);
    one.writer.close(1000, "logout").await.unwrap();
    let kept = logout_save(&players, name, before, "the house kept", None, |s| {
        s["houseData"]["location"] == "1"
    })
    .await;
    let decorations = |s: &Value| {
        s["houseData"]["rooms"].as_array().map_or(0, |rooms| {
            rooms
                .iter()
                .map(|r| r["hotspots"].as_array().map_or(0, |h| h.len()))
                .sum::<usize>()
        })
    };
    let kept_decorations = decorations(&kept);
    // The same save, moved beside the Rimmington portal.
    let exit = [2953, 3224, 0];
    // A hammer, a saw, a watering can (8), a bagged plant, 1000 coins and
    // the house teleport's runes; Construction at level 6, Magic at 40. The save has not finished the tutorial, so
    // Skills.addExperience clamps every skill but Hitpoints at 175
    // experience: Construction and Farming start at none.
    let tools = [
        (0, 2347, 1),
        (1, 8794, 1),
        (2, 5340, 1),
        (3, 8431, 1),
        (4, 995, 1000),
        (5, 563, 1),
        (6, 556, 1),
        (7, 557, 1),
    ];
    write_save_with(&players, name, name, exit, &tools, |save| {
        save["skills"][22]["static"] = Value::String("6".into());
        save["skills"][22]["dynamic"] = Value::String("6".into());
        save["skills"][22]["experience"] = Value::String("0.0".into());
        save["skills"][19]["experience"] = Value::String("0.0".into());
        save["skills"][6]["static"] = Value::String("40".into());
        save["skills"][6]["dynamic"] = Value::String("40".into());
        save["skills"][6]["experience"] = Value::String("0.0".into());
    });
    let mut one = enter(address, name).await;
    let from = one.texts.len();
    one.send(scenery_option(1, 15478, 2951, 3222)).await;
    one.until_pinging(Duration::from_secs(20), "the portal's options", |c| {
        c.texts[from..]
            .iter()
            .any(|(_, _, t)| t == "Go to your house")
    })
    .await;
    let (frames, scenes) = (one.frames.len(), one.scenes.len());
    let at = one.texts[from..]
        .iter()
        .find(|(_, _, t)| t == "Go to your house")
        .map(|(_, p, _)| *p)
        .unwrap();
    assert_eq!(at >> 16, 232, "{name}: four options");
    one.send(continue_option(at >> 16, at & 0xffff)).await;
    one.until_pinging(Duration::from_secs(20), "the house's scene", |c| {
        c.scenes.len() > scenes
            && c.updates
                .last()
                .is_some_and(|(n, _)| *n > c.scenes[scenes].0)
    })
    .await;
    let garden = |c: &Client| {
        let at = c.position();
        c.scenes
            .last()
            .and_then(|(_, chunks)| chunks.get(&[at[0] >> 3, at[1] >> 3, at[2]]).copied())
    };
    let entered = one.position();
    eprintln!("{name}: in the house at {entered:?}");
    assert_eq!(
        garden(&one).map(|c| [c[0], c[1], c[2]]),
        Some([232, 633, 0]),
        "{name}: the entry tile is in a copy of the garden chunk"
    );
    assert!(
        one.opened[..]
            .iter()
            .any(|(n, id)| *n >= frames && *id == 399),
        "{name}: the load interface (399)"
    );
    let set = |c: &Client, from: usize, id: i32| {
        varps(c)
            .into_iter()
            .filter(|(n, i, _)| *n >= from && *i == id)
            .map(|(_, _, v)| v)
            .next_back()
    };
    assert_eq!(set(&one, frames, 261), Some(0), "{name}: building mode off");
    assert_eq!(set(&one, frames, 262), Some(1), "{name}: one room");

    // The house options: building mode on.
    let (frames, messages) = (one.frames.len(), one.messages.len());
    one.send(button(261, 8)).await;
    one.until_pinging(Duration::from_secs(10), "the house options (398)", |c| {
        c.opened.iter().any(|(n, id)| *n >= frames && *id == 398)
    })
    .await;
    let scenes = one.scenes.len();
    one.send(button(398, 14)).await;
    one.until_pinging(Duration::from_secs(20), "building mode", |c| {
        c.messages[messages..]
            .iter()
            .any(|(_, m)| m == "Building mode is now on.")
            && c.scenes.len() > scenes
    })
    .await;
    assert_eq!(set(&one, frames, 261), Some(1), "{name}: building mode on");
    assert_eq!(
        garden(&one).map(|c| [c[0], c[1], c[2]]),
        Some([232, 633, 0]),
        "{name}: still in the garden"
    );

    // Furniture (BuildOptionPlugin, ConstructionInterface's on(396),
    // BuildingUtils): "Build" on the garden's small plant space 2 (15367 at
    // the chunk's 4, 5) opens the build interface with the three plants;
    // the first is built after three ticks: the watering can loses a
    // charge (5339), an administrator keeps the bagged plant, 31 Construction and 31
    // Farming experience, and the plant (13434) replaces the space.
    // "Remove" asks "Really remove it?" and Yes puts the space back.
    let base = one.position();
    let leaf = [(base[0] & !7) + 4, (base[1] & !7) + 5];
    let (frames, locs) = (one.frames.len(), one.locs.len());
    let xp: HashMap<i32, i32> = [22, 19]
        .into_iter()
        .map(|skill| (skill, one.skills.get(&skill).map(|s| s.1).unwrap_or(0)))
        .collect();
    one.send(scenery_option(5, 15367, leaf[0], leaf[1])).await;
    one.until_pinging(Duration::from_secs(10), "the build interface (396)", |c| {
        c.opened.iter().any(|(n, id)| *n >= frames && *id == 396)
    })
    .await;
    let mut build = button(396, 132);
    build.payload.truncate(4);
    build.payload.extend(0i16.to_be_bytes());
    one.send(build).await;
    one.until_pinging(Duration::from_secs(10), "the plant", |c| {
        c.locs[locs..]
            .iter()
            .any(|(_, added, at, _, id)| *added && *at == leaf && *id == 13434)
    })
    .await;
    one.pump(Duration::from_millis(600)).await;
    let inventory = one.containers.get(&93).cloned().unwrap_or_default();
    assert_eq!(
        inventory.get(&2),
        Some(&(5339, 1)),
        "{name}: the can's charge"
    );
    // The character is an administrator (the development configuration):
    // BuildingUtils' `player.isAdmin()` keeps the materials.
    assert_eq!(
        inventory.get(&3),
        Some(&(8431, 1)),
        "{name}: an administrator's plant"
    );
    // The decoration's 31 experience in both skills (at the world's rate).
    let gained =
        |c: &Client, skill: i32| c.skills.get(&skill).map(|s| s.1).unwrap_or(0) - xp[&skill];
    assert!(gained(&one, 22) > 0, "{name}: Construction experience");
    assert_eq!(
        gained(&one, 22),
        gained(&one, 19),
        "{name}: as much Farming"
    );
    eprintln!(
        "{name}: built, {} experience in each skill",
        gained(&one, 22)
    );
    let (texts, locs) = (one.texts.len(), one.locs.len());
    one.send(scenery_option(5, 13434, leaf[0], leaf[1])).await;
    one.until_pinging(Duration::from_secs(10), "the removal question", |c| {
        c.texts[texts..]
            .iter()
            .any(|(_, _, t)| t == "Really remove it?")
    })
    .await;
    let yes = one.texts[texts..]
        .iter()
        .find(|(_, _, t)| t == "Yes")
        .map(|(_, p, _)| *p)
        .unwrap();
    one.send(continue_option(yes >> 16, yes & 0xffff)).await;
    one.until_pinging(Duration::from_secs(10), "the space again", |c| {
        c.locs[locs..]
            .iter()
            .any(|(_, added, at, _, id)| *added && *at == leaf && *id == 15367)
    })
    .await;

    // Rooms (BuildOptionPlugin's door hotspots, ConstructionInterface's
    // on(402), BuildRoomDialogue, BuildingUtils.buildRoom, RemovalDialogue):
    // "Build" on the garden's east door space (15313 at the chunk's 7, 3)
    // opens the room list; the parlour (button 160) asks how to turn it,
    // draws its ghost and "Build" buys it for 1000 coins (an administrator
    // pays too): the house is rebuilt with a copy of the parlour chunk
    // (232, 639) east of the garden. The same door space then asks "Remove
    // the parlour?" and Yes rebuilds the house without it.
    let base = one.position();
    let door = [(base[0] & !7) + 7, (base[1] & !7) + 3];
    let east = [(base[0] >> 3) + 1, base[1] >> 3, base[2]];
    // The chunk east of the player's in the last scene (a rebuild is a new
    // instance region).
    let east_chunk = |c: &Client| {
        let at = c.position();
        c.scenes
            .last()
            .and_then(|(_, chunks)| chunks.get(&[(at[0] >> 3) + 1, at[1] >> 3, at[2]]).copied())
            .map(|c| [c[0], c[1], c[2]])
    };
    let frames = one.frames.len();
    one.send(scenery_option(5, 15313, door[0], door[1])).await;
    one.until_pinging(Duration::from_secs(10), "the room list (402)", |c| {
        c.opened.iter().any(|(n, id)| *n >= frames && *id == 402)
    })
    .await;
    let (texts, locs) = (one.texts.len(), one.locs.len());
    one.send(button(402, 160)).await;
    one.until_pinging(Duration::from_secs(10), "the rotation options", |c| {
        c.texts[texts..]
            .iter()
            .any(|(_, _, t)| t == "Rotate clockwise")
    })
    .await;
    one.pump(Duration::from_millis(600)).await;
    assert!(
        one.locs[locs..]
            .iter()
            .any(|(_, added, at, _, _)| *added && at[0] >> 3 == east[0] && at[1] >> 3 == east[1]),
        "{name}: the ghost room east of the garden"
    );
    let build = one.texts[texts..]
        .iter()
        .find(|(_, _, t)| t == "Build")
        .map(|(_, p, _)| *p)
        .unwrap();
    let (messages, scenes) = (one.messages.len(), one.scenes.len());
    one.send(continue_option(build >> 16, build & 0xffff)).await;
    one.until_pinging(
        Duration::from_secs(20),
        "the house rebuilt with the parlour",
        |c| {
            c.messages[messages..]
                .iter()
                .any(|(_, m)| m == "Building room PARLOUR.")
                && c.scenes.len() > scenes
        },
    )
    .await;
    one.pump(Duration::from_millis(1200)).await;
    assert_eq!(
        east_chunk(&one),
        Some([232, 639, 0]),
        "{name}: a copy of the parlour chunk east of the garden"
    );
    let inventory = one.containers.get(&93).cloned().unwrap_or_default();
    assert_eq!(inventory.get(&4), None, "{name}: the 1000 coins paid");
    let texts = one.texts.len();
    let door = {
        let at = one.position();
        [(at[0] & !7) + 7, (at[1] & !7) + 3]
    };
    one.send(scenery_option(5, 15313, door[0], door[1])).await;
    one.until_pinging(
        Duration::from_secs(10),
        "the room's removal question",
        |c| {
            c.texts[texts..]
                .iter()
                .any(|(_, _, t)| t == "Remove the parlour?")
        },
    )
    .await;
    let yes = one.texts[texts..]
        .iter()
        .find(|(_, _, t)| t == "Yes")
        .map(|(_, p, _)| *p)
        .unwrap();
    let scenes = one.scenes.len();
    one.send(continue_option(yes >> 16, yes & 0xffff)).await;
    one.until_pinging(
        Duration::from_secs(20),
        "the house rebuilt without it",
        |c| c.scenes.len() > scenes,
    )
    .await;
    one.pump(Duration::from_millis(1200)).await;
    assert_ne!(
        east_chunk(&one),
        Some([232, 639, 0]),
        "{name}: the parlour removed"
    );
    eprintln!("{name}: a parlour added and removed");

    // Leave House: back to the portal's exit.
    let frames = one.frames.len();
    one.send(button(261, 8)).await;
    one.until_pinging(Duration::from_secs(10), "the house options again", |c| {
        c.opened.iter().any(|(n, id)| *n >= frames && *id == 398)
    })
    .await;
    one.send(button(398, 13)).await;
    one.until_pinging(Duration::from_secs(20), "the portal's exit", |c| {
        c.position() == exit
    })
    .await;

    // Teleport to House (ModernListeners.attemptHouseTeleport, button 23):
    // preEnter, the teleport to the entry tile, postEnter; the runes taken
    // and 30 experience. Then Leave House again.
    one.pump(Duration::from_secs(2)).await;
    let (frames, scenes) = (one.frames.len(), one.scenes.len());
    let magic = one.skills.get(&6).map(|s| s.1).unwrap_or(0);
    one.send(button(192, 23)).await;
    one.until_pinging(Duration::from_secs(20), "the house teleport", |c| {
        c.scenes.len() > scenes && garden(c).map(|g| [g[0], g[1], g[2]]) == Some([232, 633, 0])
    })
    .await;
    one.pump(Duration::from_millis(1200)).await;
    assert_eq!(
        set(&one, frames, 261),
        Some(0),
        "{name}: not in building mode"
    );
    let inventory = one.containers.get(&93).cloned().unwrap_or_default();
    for slot in [5, 6, 7] {
        assert_eq!(inventory.get(&slot), None, "{name}: the runes taken");
    }
    assert!(
        one.skills.get(&6).map(|s| s.1).unwrap_or(0) > magic,
        "{name}: the teleport's experience"
    );
    eprintln!("{name}: teleported to the house");
    // Building mode on again, the plant built once more, then a logout
    // straight from the house: the save holds the new decoration (each
    // furnishing change writes the save view, not only the house options).
    let (frames, messages) = (one.frames.len(), one.messages.len());
    one.send(button(261, 8)).await;
    one.until_pinging(
        Duration::from_secs(10),
        "the house options once more",
        |c| c.opened.iter().any(|(n, id)| *n >= frames && *id == 398),
    )
    .await;
    let scenes = one.scenes.len();
    one.send(button(398, 14)).await;
    one.until_pinging(Duration::from_secs(20), "building mode again", |c| {
        c.messages[messages..]
            .iter()
            .any(|(_, m)| m == "Building mode is now on.")
            && c.scenes.len() > scenes
    })
    .await;
    let base = one.position();
    let leaf = [(base[0] & !7) + 4, (base[1] & !7) + 5];
    let (frames, locs) = (one.frames.len(), one.locs.len());
    one.send(scenery_option(5, 15367, leaf[0], leaf[1])).await;
    one.until_pinging(Duration::from_secs(10), "the build interface again", |c| {
        c.opened.iter().any(|(n, id)| *n >= frames && *id == 396)
    })
    .await;
    let mut build = button(396, 132);
    build.payload.truncate(4);
    build.payload.extend(0i16.to_be_bytes());
    one.send(build).await;
    one.until_pinging(Duration::from_secs(10), "the plant again", |c| {
        c.locs[locs..]
            .iter()
            .any(|(_, added, at, _, id)| *added && *at == leaf && *id == 13434)
    })
    .await;
    one.pump(Duration::from_millis(600)).await;
    let before = save_stamp(&players, name);
    one.writer.close(1000, "logout").await.unwrap();
    let saved = logout_save(
        &players,
        name,
        before,
        "the plant built before the logout",
        None,
        |s| s["houseData"]["location"] == "1",
    )
    .await;
    assert_eq!(
        decorations(&saved),
        kept_decorations + 1,
        "{name}: the plant saved: {}",
        saved["houseData"]
    );
    house_servant_part(address, saves, name, exit).await;
}

/// House servants (HouseServantDialogue, HouseManager's
/// checkForAndSpawnServant, the bank fetch's return pulse): the house's
/// owner, at Construction 20 with 500 coins, hires Rick (4235) at the
/// Ardougne guild. The save is then given a demon butler (the quickest
/// fetch, 11 ticks) and 30 planks in the bank: entering the house spawns
/// the butler (4243), which is sent to the bank for planks and comes back
/// with 26 (its capacity); the save holds one use and 4 planks left in the
/// bank. Leaving the house clears the butler with the house's regions.
async fn house_servant_part(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
    name: &str,
    exit: [i32; 3],
) {
    let players = saves.join("players");
    let house = {
        let text = std::fs::read_to_string(players.join(format!("{name}.json"))).unwrap();
        let save: Value = serde_json::from_str(&text).unwrap();
        save["houseData"].clone()
    };
    let hirer = "househirer";
    let (mut one, rick) = near_npc(
        address,
        saves,
        hirer,
        [2669, 3331, 0],
        &[(0, 995, 500)],
        |save| {
            save["houseData"] = house.clone();
            save["skills"][22]["static"] = Value::String("20".into());
            save["skills"][22]["dynamic"] = Value::String("20".into());
        },
        4235,
    )
    .await;
    converse(
        &mut one,
        rick,
        Press::Talk,
        "You're not aristocracy, but I suppose you'd do. Do you",
        242,
    )
    .await;
    for (press, expect, chatbox) in [
        (Press::Next, "You're hired!", 230),
        (Press::Pick("You're hired!"), "You're hired!", 64),
        (
            Press::Next,
            "Alright, sir. I can start work immediately.",
            241,
        ),
        (Press::Next, "The servant heads to your house.", 210),
    ] {
        converse(&mut one, rick, press, expect, chatbox).await;
    }
    one.pump(Duration::from_millis(600)).await;
    let inventory = one.containers.get(&93).cloned().unwrap_or_default();
    assert_eq!(inventory.get(&0), None, "{hirer}: Rick's 500 coins paid");
    let before = save_stamp(&players, hirer);
    one.writer.close(1000, "logout").await.unwrap();
    logout_save(&players, hirer, before, "Rick hired", None, |s| {
        s["houseData"]["servant"]["type"] == "1" && s["houseData"]["servant"]["uses"] == "0"
    })
    .await;
    eprintln!("{hirer}: Rick hired");

    // A demon butler and 30 planks in the bank, beside the house portal.
    write_save_with(&players, hirer, hirer, exit, &[], |save| {
        save["houseData"]["servant"] =
            serde_json::json!({"type": "5", "uses": "0", "greet": false});
        save["core_data"]["bank"] = serde_json::json!([
            {"slot": "0", "id": "960", "amount": "30", "charge": "1000"}]);
    });
    let mut one = enter(address, hirer).await;
    let from = one.texts.len();
    one.send(scenery_option(1, 15478, 2951, 3222)).await;
    one.until_pinging(Duration::from_secs(20), "the portal's options", |c| {
        c.texts[from..]
            .iter()
            .any(|(_, _, t)| t == "Go to your house")
    })
    .await;
    let at = one.texts[from..]
        .iter()
        .find(|(_, _, t)| t == "Go to your house")
        .map(|(_, p, _)| *p)
        .unwrap();
    one.send(continue_option(at >> 16, at & 0xffff)).await;
    one.until_pinging(Duration::from_secs(20), "the butler in the house", |c| {
        c.npcs.actors.iter().any(|(_, n)| n.type_id == 4243)
    })
    .await;
    eprintln!("{hirer}: the demon butler spawned at {:?}", one.position());
    let butler = one
        .npcs
        .actors
        .iter()
        .find(|(_, n)| n.type_id == 4243)
        .map(|(i, _)| *i as i32)
        .unwrap();
    converse(&mut one, butler, Press::Talk, "Yes, sir?", 242).await;
    for (press, expect, chatbox) in [
        (Press::Next, "Go to the bank/sawmill...", 232),
        (
            Press::Pick("Go to the bank/sawmill..."),
            "Go to the bank",
            232,
        ),
        (Press::Pick("Go to the bank"), "Mahogany planks", 234),
        (
            Press::Pick("Planks"),
            "I have returned with what you asked me to",
            242,
        ),
    ] {
        converse(&mut one, butler, press, expect, chatbox).await;
    }
    let last = one.texts.last().map_or(0, |(_, p, _)| *p);
    one.send(continue_option(last >> 16, 5)).await;
    one.until_pinging(Duration::from_secs(10), "the planks handed over", |c| {
        c.containers
            .get(&93)
            .is_some_and(|i| i.values().filter(|(id, _)| *id == 960).count() == 26)
    })
    .await;
    eprintln!("{hirer}: 26 planks fetched from the bank");

    // Leave House: the butler is cleared with the house.
    let frames = one.frames.len();
    one.send(button(261, 8)).await;
    one.until_pinging(Duration::from_secs(10), "the house options", |c| {
        c.opened.iter().any(|(n, id)| *n >= frames && *id == 398)
    })
    .await;
    one.send(button(398, 13)).await;
    one.until_pinging(Duration::from_secs(20), "the portal's exit", |c| {
        c.position() == exit
    })
    .await;
    one.pump(Duration::from_millis(1200)).await;
    assert!(
        !one.npcs.actors.iter().any(|(_, n)| n.type_id == 4243),
        "{hirer}: the butler left with the house"
    );
    let before = save_stamp(&players, hirer);
    one.writer.close(1000, "logout").await.unwrap();
    logout_save(&players, hirer, before, "the fetch's use", None, |s| {
        s["houseData"]["servant"]["uses"] == "1"
            && s["core_data"]["bank"]
                .as_array()
                .is_some_and(|b| b.iter().any(|i| i["id"] == "960" && i["amount"] == "4"))
    })
    .await;

    house_tablet_part(address, saves, hirer, exit).await;
}

/// The house teleport tablet (HouseTeleTabOptionListener over
/// `global_items::tablets::house_tablet`): "Break" on one of two tablets
/// (8013) beside the Rimmington portal teleports into the house's garden
/// and takes one tablet; then Leave House.
async fn house_tablet_part(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
    name: &str,
    exit: [i32; 3],
) {
    let players = saves.join("players");
    write_save_with(&players, name, name, exit, &[(0, 8013, 2)], |_| {});
    let mut one = enter(address, name).await;
    one.pump(Duration::from_secs(2)).await;
    let scenes = one.scenes.len();
    one.send(item_option1(8013, 0)).await;
    one.until_pinging(Duration::from_secs(20), "the tablet's teleport", |c| {
        let at = c.position();
        c.scenes.len() > scenes
            && c.scenes
                .last()
                .and_then(|(_, chunks)| chunks.get(&[at[0] >> 3, at[1] >> 3, at[2]]).copied())
                .map(|g| [g[0], g[1], g[2]])
                == Some([232, 633, 0])
    })
    .await;
    one.pump(Duration::from_millis(1200)).await;
    let inventory = one.containers.get(&93).cloned().unwrap_or_default();
    assert_eq!(
        inventory.get(&0),
        Some(&(8013, 1)),
        "{name}: one tablet broken"
    );
    eprintln!("{name}: the house tablet teleported into the garden");
    let frames = one.frames.len();
    one.send(button(261, 8)).await;
    one.until_pinging(Duration::from_secs(10), "the house options", |c| {
        c.opened.iter().any(|(n, id)| *n >= frames && *id == 398)
    })
    .await;
    one.send(button(398, 13)).await;
    one.until_pinging(Duration::from_secs(20), "the portal's exit", |c| {
        c.position() == exit
    })
    .await;
    let before = save_stamp(&players, name);
    one.writer.close(1000, "logout").await.unwrap();
    logout_save(
        &players,
        name,
        before,
        "the tablet part's logout",
        None,
        |_| true,
    )
    .await;

    house_chapel_part(address, saves, name, exit).await;
}

/// The chapel (world::construction::chapel): a chapel east of the garden
/// with a gilded altar and two marble burners, entered in building mode. "Light" on the west burner
/// (BurnerListener) burns the marrentill and lights it; two bones used on
/// the altar (BoneOfferPlugin) are offered one every fifth tick with "The
/// gods are pleased with your offering." (one burner lit: 4.5 x 3.0 each);
/// the saved Prayer experience is 27. Then Leave House.
async fn house_chapel_part(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
    name: &str,
    exit: [i32; 3],
) {
    let players = saves.join("players");
    let items = [(0, 526, 1), (1, 526, 1), (2, 590, 1), (3, 251, 1)];
    write_save_with(&players, name, name, exit, &items, |save| {
        let spot = |index: &str, decoration: &str| serde_json::json!({"hotspotIndex": index, "decorationIndex": decoration});
        let chapel = serde_json::json!({"z": "0", "x": "5", "y": "3", "properties": "12",
            "rotation": "0", "hotspots": [spot("0", "6"), spot("5", "6"), spot("6", "6")]});
        let rooms = save["houseData"]["rooms"].as_array_mut().unwrap();
        rooms.retain(|r| !(r["z"] == "0" && r["x"] == "5" && r["y"] == "3"));
        rooms.push(chapel);
        save["skills"][5]["experience"] = Value::String("0.0".into());
    });
    let mut one = enter(address, name).await;
    let from = one.texts.len();
    one.send(scenery_option(1, 15478, 2951, 3222)).await;
    one.until_pinging(Duration::from_secs(20), "the portal's options", |c| {
        c.texts[from..]
            .iter()
            .any(|(_, _, t)| t == "Go to your house (building mode)")
    })
    .await;
    // Building mode: the garden's door space to the chapel is open (in
    // non-building mode it is the style's door, ConstructionDoorPlugin's,
    // which is not ported).
    let at = one.texts[from..]
        .iter()
        .find(|(_, _, t)| t == "Go to your house (building mode)")
        .map(|(_, p, _)| *p)
        .unwrap();
    one.send(continue_option(at >> 16, at & 0xffff)).await;
    one.until_pinging(Duration::from_secs(20), "the garden", |c| {
        let at = c.position();
        c.scenes
            .last()
            .and_then(|(_, chunks)| chunks.get(&[at[0] >> 3, at[1] >> 3, at[2]]).copied())
            .is_some_and(|g| [g[0], g[1], g[2]] == [232, 633, 0])
    })
    .await;
    one.pump(Duration::from_millis(1500)).await;
    // The garden is the region's chunk (4, 3); the chapel is (5, 3).
    let at = one.position();
    let (bx, by) = ((at[0] & !7) - 32, (at[1] & !7) - 24);
    let said =
        |c: &Client, from: usize, line: &str| c.messages[from..].iter().any(|(_, m)| m == line);
    let from = one.messages.len();
    one.send(scenery_option(1, 13212, bx + 41, by + 29)).await;
    one.until_pinging(Duration::from_secs(20), "the burner lit", |c| {
        said(c, from, "You burn some marrentill in the incense burner.")
    })
    .await;
    one.pump(Duration::from_millis(1500)).await;
    eprintln!("{name}: the west burner lit");
    let from = one.messages.len();
    one.send(use_with_scenery(526, 0, 13197, bx + 43, by + 29))
        .await;
    one.until_pinging(Duration::from_secs(30), "both bones offered", |c| {
        c.messages[from..]
            .iter()
            .filter(|(_, m)| m == "The gods are pleased with your offering.")
            .count()
            == 2
    })
    .await;
    one.pump(Duration::from_millis(1200)).await;
    let inventory = one.containers.get(&93).cloned().unwrap_or_default();
    assert!(
        !inventory.values().any(|(id, _)| *id == 526 || *id == 251),
        "{name}: the bones and the marrentill are gone: {inventory:?}"
    );
    eprintln!("{name}: two bones offered on the gilded altar");
    let frames = one.frames.len();
    one.send(button(261, 8)).await;
    one.until_pinging(Duration::from_secs(10), "the house options", |c| {
        c.opened.iter().any(|(n, id)| *n >= frames && *id == 398)
    })
    .await;
    one.send(button(398, 13)).await;
    one.until_pinging(Duration::from_secs(20), "the portal's exit", |c| {
        c.position() == exit
    })
    .await;
    let before = save_stamp(&players, name);
    one.writer.close(1000, "logout").await.unwrap();
    logout_save(
        &players,
        name,
        before,
        "the offerings' experience",
        None,
        |s| s["skills"][5]["experience"] == "27.0",
    )
    .await;
    house_door_part(address, saves, name, exit).await;
}

/// ConstructionDoorPlugin: with a parlour east of the garden, the character
/// enters the house outside building mode, so the parlour's west door space
/// is the basic wood style's pair of doors (13101 and 13100). "Open" on the
/// first swings both open (13103 and 13102, `DoorActionHandler.open` with
/// the plugin's replacement ids) and the character walks from the garden
/// into the parlour through the doorway.
async fn house_door_part(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
    name: &str,
    exit: [i32; 3],
) {
    let players = saves.join("players");
    write_save_with(&players, name, name, exit, &[], |save| {
        let parlour = serde_json::json!({"z": "0", "x": "5", "y": "3", "properties": "0",
            "rotation": "0", "hotspots": []});
        let rooms = save["houseData"]["rooms"].as_array_mut().unwrap();
        rooms.retain(|r| !(r["z"] == "0" && r["x"] == "5" && r["y"] == "3"));
        rooms.push(parlour);
    });
    let mut one = enter(address, name).await;
    let from = one.texts.len();
    one.send(scenery_option(1, 15478, 2951, 3222)).await;
    one.until_pinging(Duration::from_secs(20), "the portal's options", |c| {
        c.texts[from..]
            .iter()
            .any(|(_, _, t)| t == "Go to your house")
    })
    .await;
    let at = one.texts[from..]
        .iter()
        .find(|(_, _, t)| t == "Go to your house")
        .map(|(_, p, _)| *p)
        .unwrap();
    one.send(continue_option(at >> 16, at & 0xffff)).await;
    one.until_pinging(Duration::from_secs(20), "the garden", |c| {
        let at = c.position();
        c.scenes
            .last()
            .and_then(|(_, chunks)| chunks.get(&[at[0] >> 3, at[1] >> 3, at[2]]).copied())
            .is_some_and(|g| [g[0], g[1], g[2]] == [232, 633, 0])
    })
    .await;
    one.pump(Duration::from_millis(1500)).await;
    // The garden is the region's chunk (4, 3); the parlour is (5, 3).
    let at = one.position();
    let (bx, by) = ((at[0] & !7) - 32, (at[1] & !7) - 24);
    let from = one.loc_changes.len();
    one.send(scenery_option(1, 13101, bx + 40, by + 27)).await;
    one.until_pinging(Duration::from_secs(20), "the parlour's doors open", |c| {
        let seen = |id: i32| c.loc_changes[from..].iter().any(|(_, _, i)| *i == Some(id));
        seen(13102) && seen(13103)
    })
    .await;
    one.pump(Duration::from_millis(1500)).await;
    eprintln!(
        "{name}: the parlour's doors opened: {:?}",
        &one.loc_changes[from..]
    );
    let inside = [bx + 42, by + 27, at[2]];
    one.send(actions::worldspace_walk(inside[0], inside[1], false))
        .await;
    let steps = track_walk(&mut one, Duration::from_secs(15), inside).await;
    assert_eq!(
        steps.last(),
        Some(&inside),
        "{name}: walks from the garden into the parlour: {steps:?}"
    );
    eprintln!("{name}: walked into the parlour: {steps:?}");
    let frames = one.frames.len();
    one.send(button(261, 8)).await;
    one.until_pinging(Duration::from_secs(10), "the house options", |c| {
        c.opened.iter().any(|(n, id)| *n >= frames && *id == 398)
    })
    .await;
    one.send(button(398, 13)).await;
    one.until_pinging(Duration::from_secs(20), "the portal's exit", |c| {
        c.position() == exit
    })
    .await;
    let before = save_stamp(&players, name);
    one.writer.close(1000, "logout").await.unwrap();
    logout_save(
        &players,
        name,
        before,
        "the logout after the doors",
        None,
        |_| true,
    )
    .await;
    house_study_part(address, saves, name, exit).await;
}

/// LecternPlugin and TeleTabInterface: with a study east of the garden (a
/// mahogany eagle lectern), Magic 70 and the materials of one Varrock
/// tablet, the character opens the study's doors, studies the lectern (the
/// tablet interface 400 opens two ticks later) and presses the Varrock tablet (button 15): the
/// soft clay and runes are taken, the tablet (8007) made and the save holds
/// 35 Magic experience.
async fn house_study_part(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
    name: &str,
    exit: [i32; 3],
) {
    let players = saves.join("players");
    let items = [(0, 1761, 1), (1, 563, 1), (2, 554, 1), (3, 556, 3)];
    write_save_with(&players, name, name, exit, &items, |save| {
        let study = serde_json::json!({"z": "0", "x": "5", "y": "3", "properties": "10",
            "rotation": "0", "hotspots": [{"hotspotIndex": "1", "decorationIndex": "5"}]});
        let rooms = save["houseData"]["rooms"].as_array_mut().unwrap();
        rooms.retain(|r| !(r["z"] == "0" && r["x"] == "5" && r["y"] == "3"));
        rooms.push(study);
        save["skills"][6]["static"] = Value::String("70".into());
        save["skills"][6]["dynamic"] = Value::String("70".into());
        save["skills"][6]["experience"] = Value::String("0.0".into());
    });
    let mut one = enter(address, name).await;
    let from = one.texts.len();
    one.send(scenery_option(1, 15478, 2951, 3222)).await;
    one.until_pinging(Duration::from_secs(20), "the portal's options", |c| {
        c.texts[from..]
            .iter()
            .any(|(_, _, t)| t == "Go to your house")
    })
    .await;
    let at = one.texts[from..]
        .iter()
        .find(|(_, _, t)| t == "Go to your house")
        .map(|(_, p, _)| *p)
        .unwrap();
    one.send(continue_option(at >> 16, at & 0xffff)).await;
    one.until_pinging(Duration::from_secs(20), "the garden", |c| {
        let at = c.position();
        c.scenes
            .last()
            .and_then(|(_, chunks)| chunks.get(&[at[0] >> 3, at[1] >> 3, at[2]]).copied())
            .is_some_and(|g| [g[0], g[1], g[2]] == [232, 633, 0])
    })
    .await;
    one.pump(Duration::from_millis(1500)).await;
    // The study is the region's chunk (5, 3); its lectern hotspot is (2, 2),
    // behind the study's closed west doors.
    let at = one.position();
    let (bx, by) = ((at[0] & !7) - 32, (at[1] & !7) - 24);
    let from = one.loc_changes.len();
    one.send(scenery_option(1, 13101, bx + 40, by + 27)).await;
    one.until_pinging(Duration::from_secs(20), "the study's doors open", |c| {
        c.loc_changes[from..]
            .iter()
            .any(|(_, _, i)| *i == Some(13103))
    })
    .await;
    one.pump(Duration::from_millis(1200)).await;
    let frames = one.frames.len();
    one.send(scenery_option(1, 13647, bx + 42, by + 26)).await;
    one.until_pinging(Duration::from_secs(20), "the tablet interface", |c| {
        c.opened.iter().any(|(n, id)| *n >= frames && *id == 400)
    })
    .await;
    one.pump(Duration::from_millis(600)).await;
    eprintln!("{name}: studied the mahogany eagle lectern");
    one.send(button(400, 15)).await;
    one.until_pinging(Duration::from_secs(20), "the Varrock tablet", |c| {
        let inventory = c.containers.get(&93).cloned().unwrap_or_default();
        inventory.values().any(|(id, _)| *id == 8007)
            && !inventory.values().any(|(id, _)| *id == 1761)
    })
    .await;
    eprintln!("{name}: made a Varrock tablet");
    one.pump(Duration::from_millis(1200)).await;
    let frames = one.frames.len();
    one.send(button(261, 8)).await;
    one.until_pinging(Duration::from_secs(10), "the house options", |c| {
        c.opened.iter().any(|(n, id)| *n >= frames && *id == 398)
    })
    .await;
    one.send(button(398, 13)).await;
    one.until_pinging(Duration::from_secs(20), "the portal's exit", |c| {
        c.position() == exit
    })
    .await;
    let before = save_stamp(&players, name);
    one.writer.close(1000, "logout").await.unwrap();
    logout_save(
        &players,
        name,
        before,
        "the tablet's experience",
        None,
        |s| s["skills"][6]["experience"] == "35.0",
    )
    .await;
    house_portal_chamber_part(address, saves, name, exit).await;
}

/// PortalChamberPlugin, DirectPortalDialogue and PortalChamberDialogue:
/// with a portal chamber east of the garden (a teleport focus, a teak frame
/// on PORTAL1) and the runes of a Varrock portal, the character enters in
/// building mode, directs the focus ("Portal 1", "Varrock Portal"): the
/// runes are taken and the house reloads with the directed portal (13615).
/// Entering it takes the character to Varrock, and the logout save holds the
/// frame's new decoration (index 3, TEAK_VARROCK_PORTAL).
async fn house_portal_chamber_part(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
    name: &str,
    exit: [i32; 3],
) {
    let players = saves.join("players");
    let items = [(0, 554, 100), (1, 556, 300), (2, 563, 100)];
    write_save_with(&players, name, name, exit, &items, |save| {
        let spot = |index: &str, decoration: &str| serde_json::json!({"hotspotIndex": index, "decorationIndex": decoration});
        let chamber = serde_json::json!({"z": "0", "x": "5", "y": "3", "properties": "13",
            "rotation": "0", "hotspots": [spot("0", "0"), spot("1", "0")]});
        let rooms = save["houseData"]["rooms"].as_array_mut().unwrap();
        rooms.retain(|r| !(r["z"] == "0" && r["x"] == "5" && r["y"] == "3"));
        rooms.push(chamber);
    });
    let mut one = enter(address, name).await;
    let pick = |c: &Client, from: usize, text: &str| {
        c.texts[from..]
            .iter()
            .find(|(_, _, t)| t == text)
            .map(|(_, p, _)| *p)
    };
    let from = one.texts.len();
    one.send(scenery_option(1, 15478, 2951, 3222)).await;
    one.until_pinging(Duration::from_secs(20), "the portal's options", |c| {
        pick(c, from, "Go to your house (building mode)").is_some()
    })
    .await;
    let at = pick(&one, from, "Go to your house (building mode)").unwrap();
    one.send(continue_option(at >> 16, at & 0xffff)).await;
    one.until_pinging(Duration::from_secs(20), "the garden", |c| {
        let at = c.position();
        c.scenes
            .last()
            .and_then(|(_, chunks)| chunks.get(&[at[0] >> 3, at[1] >> 3, at[2]]).copied())
            .is_some_and(|g| [g[0], g[1], g[2]] == [232, 633, 0])
    })
    .await;
    one.pump(Duration::from_millis(1500)).await;
    // The garden is the region's chunk (4, 3); the chamber is (5, 3), its
    // focus at (3, 3) and PORTAL1 at (0, 3).
    let at = one.position();
    let (bx, by) = ((at[0] & !7) - 32, (at[1] & !7) - 24);
    let from = one.texts.len();
    one.send(scenery_option(1, 13640, bx + 43, by + 27)).await;
    one.until_pinging(Duration::from_secs(20), "the portal choice", |c| {
        pick(c, from, "Portal 1").is_some()
    })
    .await;
    let at = pick(&one, from, "Portal 1").unwrap();
    let from = one.texts.len();
    one.send(continue_option(at >> 16, at & 0xffff)).await;
    one.until_pinging(Duration::from_secs(20), "the destinations", |c| {
        pick(c, from, "Varrock Portal").is_some()
    })
    .await;
    let at = pick(&one, from, "Varrock Portal").unwrap();
    one.send(continue_option(at >> 16, at & 0xffff)).await;
    one.until_pinging(Duration::from_secs(20), "the runes paid", |c| {
        let inventory = c.containers.get(&93).cloned().unwrap_or_default();
        !inventory
            .values()
            .any(|(id, _)| [554, 556, 563].contains(id))
    })
    .await;
    one.pump(Duration::from_millis(2500)).await;
    eprintln!("{name}: directed the portal to Varrock");
    // The reload kept the local tile: the character stands in the chamber.
    let at = one.position();
    let (bx, by) = ((at[0] & !7) - 40, (at[1] & !7) - 24);
    one.send(scenery_option(1, 13615, bx + 40, by + 27)).await;
    one.until_pinging(Duration::from_secs(30), "Varrock", |c| {
        c.position() == [3213, 3428, 0]
    })
    .await;
    eprintln!("{name}: entered the Varrock portal");
    one.pump(Duration::from_millis(1200)).await;
    let before = save_stamp(&players, name);
    one.writer.close(1000, "logout").await.unwrap();
    logout_save(&players, name, before, "the directed portal", None, |s| {
        s["houseData"]["rooms"].as_array().is_some_and(|rooms| {
            rooms.iter().any(|r| {
                r["properties"] == "13"
                    && r["hotspots"].as_array().is_some_and(|h| {
                        h.iter()
                            .any(|h| h["hotspotIndex"] == "1" && h["decorationIndex"] == "3")
                    })
            })
        })
    })
    .await;
    house_workshop_part(address, saves, name, exit).await;
}

/// WorkbenchListeners, ConstructionInterface's flatpack branch, StaySeated
/// and FlatpackListener: with a workshop east of the garden (an oak
/// workbench and its stool), two planks, a hammer and a saw, the character
/// enters in building mode and works at the bench (the workbench interface
/// 397 opens), picks the chairs (111: the build interface 396 opens) and
/// builds the crude chair: the planks become its flatpack (8496) and the
/// save holds 58 Construction experience. Then, with a parlour in the
/// workshop's place, the flatpack used on the parlour's chair space builds
/// the crude chair (13581) for no experience, and the save holds the
/// chair's decoration.
async fn house_workshop_part(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
    name: &str,
    exit: [i32; 3],
) {
    let players = saves.join("players");
    let pick = |c: &Client, from: usize, text: &str| {
        c.texts[from..]
            .iter()
            .find(|(_, _, t)| t == text)
            .map(|(_, p, _)| *p)
    };
    // The building-mode entry from Rimmington's portal; the base of the
    // house region afterwards.
    async fn building(
        one: &mut Client,
        pick: impl Fn(&Client, usize, &str) -> Option<i32>,
    ) -> (i32, i32) {
        let from = one.texts.len();
        one.send(scenery_option(1, 15478, 2951, 3222)).await;
        one.until_pinging(Duration::from_secs(20), "the portal's options", |c| {
            pick(c, from, "Go to your house (building mode)").is_some()
        })
        .await;
        let at = pick(one, from, "Go to your house (building mode)").unwrap();
        one.send(continue_option(at >> 16, at & 0xffff)).await;
        one.until_pinging(Duration::from_secs(20), "the garden", |c| {
            let at = c.position();
            c.scenes
                .last()
                .and_then(|(_, chunks)| chunks.get(&[at[0] >> 3, at[1] >> 3, at[2]]).copied())
                .is_some_and(|g| [g[0], g[1], g[2]] == [232, 633, 0])
        })
        .await;
        one.pump(Duration::from_millis(1500)).await;
        let at = one.position();
        ((at[0] & !7) - 32, (at[1] & !7) - 24)
    }
    let items = [(0, 960, 2), (1, 2347, 1), (2, 8794, 1)];
    write_save_with(&players, name, name, exit, &items, |save| {
        let spot = |index: &str| serde_json::json!({"hotspotIndex": index, "decorationIndex": "1"});
        let workshop = serde_json::json!({"z": "0", "x": "5", "y": "3", "properties": "4",
            "rotation": "0", "hotspots": [spot("0"), spot("12"), spot("19")]});
        let rooms = save["houseData"]["rooms"].as_array_mut().unwrap();
        rooms.retain(|r| !(r["z"] == "0" && r["x"] == "5" && r["y"] == "3"));
        rooms.push(workshop);
        save["skills"][22]["experience"] = Value::String("0.0".into());
    });
    let mut one = enter(address, name).await;
    let (bx, by) = building(&mut one, pick).await;
    // The workshop is the region's chunk (5, 3), its workbench at (3, 4).
    let frames = one.frames.len();
    one.send(scenery_option(1, 13705, bx + 43, by + 28)).await;
    one.until_pinging(
        Duration::from_secs(20),
        "the workbench interface (397)",
        |c| c.opened.iter().any(|(n, id)| *n >= frames && *id == 397),
    )
    .await;
    eprintln!("{name}: works at the oak workbench");
    one.pump(Duration::from_millis(600)).await;
    let frames = one.frames.len();
    one.send(button(397, 111)).await;
    one.until_pinging(Duration::from_secs(10), "the chairs (396)", |c| {
        c.opened.iter().any(|(n, id)| *n >= frames && *id == 396)
    })
    .await;
    let mut build = button(396, 132);
    build.payload.truncate(4);
    build.payload.extend(0i16.to_be_bytes());
    one.send(build).await;
    one.until_pinging(Duration::from_secs(20), "the crude chair's flatpack", |c| {
        let inventory = c.containers.get(&93).cloned().unwrap_or_default();
        inventory.values().any(|(id, _)| *id == 8496)
            && !inventory.values().any(|(id, _)| *id == 960)
    })
    .await;
    eprintln!("{name}: made a crude chair flatpack");
    one.pump(Duration::from_millis(2400)).await;
    let frames = one.frames.len();
    one.send(button(261, 8)).await;
    one.until_pinging(Duration::from_secs(10), "the house options", |c| {
        c.opened.iter().any(|(n, id)| *n >= frames && *id == 398)
    })
    .await;
    one.send(button(398, 13)).await;
    one.until_pinging(Duration::from_secs(20), "the portal's exit", |c| {
        c.position() == exit
    })
    .await;
    let before = save_stamp(&players, name);
    one.writer.close(1000, "logout").await.unwrap();
    logout_save(
        &players,
        name,
        before,
        "the flatpack's experience",
        None,
        |s| s["skills"][22]["experience"] == "58.0",
    )
    .await;
    let items = [(0, 8496, 1), (1, 2347, 1), (2, 8794, 1)];
    write_save_with(&players, name, name, exit, &items, |save| {
        let parlour = serde_json::json!({"z": "0", "x": "5", "y": "3", "properties": "0",
            "rotation": "0", "hotspots": []});
        let rooms = save["houseData"]["rooms"].as_array_mut().unwrap();
        rooms.retain(|r| !(r["z"] == "0" && r["x"] == "5" && r["y"] == "3"));
        rooms.push(parlour);
    });
    let mut one = enter(address, name).await;
    let (bx, by) = building(&mut one, pick).await;
    // The parlour's first chair space (CHAIRS_1, hotspot 33) is at (2, 4).
    let locs = one.locs.len();
    one.send(use_with_scenery(8496, 0, 15410, bx + 42, by + 28))
        .await;
    one.until_pinging(Duration::from_secs(20), "the crude chair", |c| {
        c.locs[locs..]
            .iter()
            .any(|(_, added, at, _, id)| *added && *at == [bx + 42, by + 28] && *id == 13581)
    })
    .await;
    eprintln!("{name}: built the crude chair from its flatpack");
    one.pump(Duration::from_millis(1200)).await;
    let before = save_stamp(&players, name);
    one.writer.close(1000, "logout").await.unwrap();
    logout_save(
        &players,
        name,
        before,
        "the chair built from the flatpack",
        None,
        |s| {
            s["skills"][22]["experience"] == "58.0"
                && s["houseData"]["rooms"].as_array().is_some_and(|rooms| {
                    rooms.iter().any(|r| {
                        r["properties"] == "0"
                            && r["hotspots"].as_array().is_some_and(|h| {
                                h.iter().any(|h| {
                                    h["hotspotIndex"] == "33" && h["decorationIndex"] == "0"
                                })
                            })
                    })
                })
        },
    )
    .await;
    house_stairs_part(address, saves, name, exit).await;
}

/// StaircasePlugin and its BuildDialogue: with a skill hall east of the
/// garden (an oak staircase, 13497) and nothing above it, the character
/// enters in building mode and uses "Climb-up": the stairs lead nowhere, so
/// BuildDialogue offers a room at the top ("Yes", then "Skill Hall"); the
/// upper hall is built ("Building room SKILL_HALL_2.") and the house
/// rebuilt. "Climb-up" again takes the character to plane 1, and the save
/// holds the upper hall with its staircase down (decoration 0).
async fn house_stairs_part(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
    name: &str,
    exit: [i32; 3],
) {
    let players = saves.join("players");
    let pick = |c: &Client, from: usize, text: &str| {
        c.texts[from..]
            .iter()
            .find(|(_, _, t)| t == text)
            .map(|(_, p, _)| *p)
    };
    write_save_with(&players, name, name, exit, &[], |save| {
        let hall = serde_json::json!({"z": "0", "x": "5", "y": "3", "properties": "6",
            "rotation": "0", "hotspots": [{"hotspotIndex": "0", "decorationIndex": "0"}]});
        let rooms = save["houseData"]["rooms"].as_array_mut().unwrap();
        rooms.retain(|r| !(r["x"] == "5" && r["y"] == "3"));
        rooms.push(hall);
    });
    let mut one = enter(address, name).await;
    let from = one.texts.len();
    one.send(scenery_option(1, 15478, 2951, 3222)).await;
    one.until_pinging(Duration::from_secs(20), "the portal's options", |c| {
        pick(c, from, "Go to your house (building mode)").is_some()
    })
    .await;
    let at = pick(&one, from, "Go to your house (building mode)").unwrap();
    one.send(continue_option(at >> 16, at & 0xffff)).await;
    one.until_pinging(Duration::from_secs(20), "the garden", |c| {
        let at = c.position();
        c.scenes
            .last()
            .and_then(|(_, chunks)| chunks.get(&[at[0] >> 3, at[1] >> 3, at[2]]).copied())
            .is_some_and(|g| [g[0], g[1], g[2]] == [232, 633, 0])
    })
    .await;
    one.pump(Duration::from_millis(1500)).await;
    // The skill hall is the region's chunk (5, 3), its staircase at (3, 3).
    let at = one.position();
    let (bx, by) = ((at[0] & !7) - 32, (at[1] & !7) - 24);
    let first = "These stairs don't seem to lead anywhere. Do you";
    let from = one.texts.len();
    one.send(scenery_option(1, 13497, bx + 43, by + 27)).await;
    one.until_pinging(Duration::from_secs(20), "BuildDialogue", |c| {
        pick(c, from, first).is_some()
    })
    .await;
    let at = pick(&one, from, first).unwrap();
    let from = one.texts.len();
    one.send(continue_option(at >> 16, 3)).await;
    one.until_pinging(Duration::from_secs(20), "Yes or No", |c| {
        pick(c, from, "Yes").is_some()
    })
    .await;
    let at = pick(&one, from, "Yes").unwrap();
    let from = one.texts.len();
    one.send(continue_option(at >> 16, at & 0xffff)).await;
    one.until_pinging(Duration::from_secs(20), "the halls", |c| {
        pick(c, from, "Skill Hall").is_some()
    })
    .await;
    let at = pick(&one, from, "Skill Hall").unwrap();
    let scenes = one.scenes.len();
    one.send(continue_option(at >> 16, at & 0xffff)).await;
    one.until_pinging(Duration::from_secs(20), "the upper hall built", |c| {
        c.messages
            .iter()
            .any(|(_, m)| m == "Building room SKILL_HALL_2.")
            && c.scenes.len() > scenes
    })
    .await;
    one.pump(Duration::from_millis(2500)).await;
    eprintln!("{name}: built a skill hall at the top of the stairs");
    let at = one.position();
    let (bx, by) = ((at[0] & !63), (at[1] & !63));
    one.send(scenery_option(1, 13497, bx + 43, by + 27)).await;
    // The plane of a climb is the player update's (no rebuild follows).
    one.until_pinging(Duration::from_secs(20), "plane 1", |c| c.players.plane == 1)
        .await;
    eprintln!("{name}: climbed the staircase");
    one.pump(Duration::from_millis(1200)).await;
    let before = save_stamp(&players, name);
    one.writer.close(1000, "logout").await.unwrap();
    logout_save(&players, name, before, "the upper hall", None, |s| {
        s["houseData"]["rooms"].as_array().is_some_and(|rooms| {
            rooms.iter().any(|r| {
                r["z"] == "1"
                    && r["properties"] == "25"
                    && r["hotspots"].as_array().is_some_and(|h| {
                        h.iter()
                            .any(|h| h["hotspotIndex"] == "0" && h["decorationIndex"] == "0")
                    })
            })
        })
    })
    .await;
    house_seats_part(address, saves, name, exit).await;
}

/// ChairBenchPlugin and FireplacePlugin: with a parlour east of the garden
/// (a crude chair at its first chair space, a clay fireplace) and logs and
/// a tinderbox, the character enters in building mode and sits on the
/// chair (the ForceMovement takes it onto the chair's tile and the seated
/// pulse runs); a walk stops the pulse (its stop() lifts the interaction
/// lock), and "Light" on the fireplace takes the logs, gives 80 Firemaking
/// experience and shows the lit fireplace (13610).
async fn house_seats_part(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
    name: &str,
    exit: [i32; 3],
) {
    let players = saves.join("players");
    let pick = |c: &Client, from: usize, text: &str| {
        c.texts[from..]
            .iter()
            .find(|(_, _, t)| t == text)
            .map(|(_, p, _)| *p)
    };
    let items = [(0, 1511, 1), (1, 590, 1)];
    write_save_with(&players, name, name, exit, &items, |save| {
        let spot = |index: &str| serde_json::json!({"hotspotIndex": index, "decorationIndex": "0"});
        let parlour = serde_json::json!({"z": "0", "x": "5", "y": "3", "properties": "0",
            "rotation": "0", "hotspots": [spot("33"), spot("34")]});
        let rooms = save["houseData"]["rooms"].as_array_mut().unwrap();
        rooms.retain(|r| !(r["x"] == "5" && r["y"] == "3"));
        rooms.push(parlour);
        save["skills"][11]["experience"] = Value::String("0.0".into());
    });
    let mut one = enter(address, name).await;
    let from = one.texts.len();
    one.send(scenery_option(1, 15478, 2951, 3222)).await;
    one.until_pinging(Duration::from_secs(20), "the portal's options", |c| {
        pick(c, from, "Go to your house (building mode)").is_some()
    })
    .await;
    let at = pick(&one, from, "Go to your house (building mode)").unwrap();
    one.send(continue_option(at >> 16, at & 0xffff)).await;
    one.until_pinging(Duration::from_secs(20), "the garden", |c| {
        let at = c.position();
        c.scenes
            .last()
            .and_then(|(_, chunks)| chunks.get(&[at[0] >> 3, at[1] >> 3, at[2]]).copied())
            .is_some_and(|g| [g[0], g[1], g[2]] == [232, 633, 0])
    })
    .await;
    one.pump(Duration::from_millis(1500)).await;
    // The parlour is the region's chunk (5, 3): the crude chair at (2, 4),
    // the fireplace at (3, 7).
    let at = one.position();
    let (bx, by) = ((at[0] & !7) - 32, (at[1] & !7) - 24);
    let chair = [bx + 42, by + 28, 0];
    one.send(scenery_option(1, 13581, chair[0], chair[1])).await;
    one.until_pinging(Duration::from_secs(20), "seated on the chair", |c| {
        c.position() == chair
    })
    .await;
    eprintln!("{name}: sat on the crude chair");
    one.pump(Duration::from_millis(2400)).await;
    one.send(actions::worldspace_walk(chair[0] + 1, chair[1], false))
        .await;
    one.until_pinging(Duration::from_secs(20), "stood up", |c| {
        c.position() == [chair[0] + 1, chair[1], 0]
    })
    .await;
    one.pump(Duration::from_millis(1200)).await;
    let locs = one.locs.len();
    one.send(scenery_option(1, 13609, bx + 43, by + 31)).await;
    one.until_pinging(Duration::from_secs(20), "the lit fireplace", |c| {
        c.messages
            .iter()
            .any(|(_, m)| m == "You light the fireplace.")
            && c.locs[locs..]
                .iter()
                .any(|(_, added, _, _, id)| *added && *id == 13610)
    })
    .await;
    eprintln!("{name}: lit the fireplace");
    one.pump(Duration::from_millis(1200)).await;
    let before = save_stamp(&players, name);
    one.writer.close(1000, "logout").await.unwrap();
    logout_save(
        &players,
        name,
        before,
        "the fireplace's experience",
        None,
        |s| {
            s["skills"][11]["experience"] == "80.0"
                && s["core_data"]["inventory"]
                    .as_array()
                    .is_some_and(|i| !i.iter().any(|i| i["id"] == "1511"))
        },
    )
    .await;
}

/// The runecrafting abyss (docs/runecrafting.md, AbyssPlugin): `abyssman`
/// has Rune Mysteries complete and Enter the Abyss done (varp 492 = 4, from
/// the save), so the Edgeville Mage of Zamorak (2257) shows as the
/// teleporting mage (2259) and its Teleport option takes him to the abyss's
/// outer ring. Placed by the gap north-east of the centre (the obstacle
/// 7149, a gap at varbit 625 = 0) with Agility 99, he squeezes through to
/// the inner ring, then exits through the air rift (7139) to the air altar.
async fn abyss_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let said = |c: &Client, from: usize, line: &str| {
        c.messages[from..].iter().any(|(_, m)| m.contains(line))
    };
    let in_abyss = |c: &Client| {
        let [x, y, z] = c.position();
        z == 0 && (3000..3080).contains(&x) && (4800..4870).contains(&y)
    };
    let radius = |at: [i32; 3]| {
        let (dx, dy) = (f64::from(at[0] - 3039), f64::from(at[1] - 4832));
        (dx * dx + dy * dy).sqrt()
    };
    let edgeville = [3105, 3552, 0];
    write_save_with(&players, "traceone", "abyssman", edgeville, &[], |save| {
        save["skills"][16]["static"] = Value::String("99".into());
        save["skills"][16]["dynamic"] = Value::String("99".into());
        save["quests"]["questStages"] = serde_json::json!([{"questId": "27", "questStage": "100"}]);
        save["varps"] = serde_json::json!([
            {"index": "492", "bitArray": [{"offset": "0", "value": "4"}]}
        ]);
    });
    let mut man = enter(address, "abyssman").await;
    let mage = |c: &Client| {
        c.npcs
            .actors
            .iter()
            .find(|(_, n)| n.type_id == 2257)
            .map(|(i, _)| *i as i32)
    };
    man.until(
        Duration::from_secs(15),
        "the Mage of Zamorak in view",
        |c| mage(c).is_some(),
    )
    .await;
    // Teleport is the cache's fourth option of 2259 (2257 shows none).
    npc_action_until(
        &mut man,
        "the mage's teleport",
        mage,
        |index| npc_option(4, index),
        in_abyss,
    )
    .await;
    eprintln!("abyssman: the mage's Teleport to {:?}", man.position());
    let mut ping = Instant::now();
    let ring = radius(man.position());
    assert!(
        (22.0..27.0).contains(&ring),
        "the outer ring: radius {ring}"
    );
    man.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    let saved = players.join("abyssman.json");
    let mut save: Value = serde_json::from_str(&std::fs::read_to_string(&saved).unwrap()).unwrap();
    save["core_data"]["location"] = Value::String("3052,4854,0".into());
    std::fs::write(&saved, serde_json::to_string(&save).unwrap()).unwrap();
    let mut man = enter(address, "abyssman").await;
    for _ in 0..10 {
        man.pump_pinging(&mut ping, Duration::from_millis(200))
            .await;
    }
    let from = man.messages.len();
    man.send(scenery_option(1, 7149, 3049, 4849)).await;
    man.until_pinging(Duration::from_secs(40), "the inner ring", |c| {
        radius(c.position()) < 17.0
    })
    .await;
    assert!(
        said(
            &man,
            from,
            "You attempt to squeeze through the narrow gap..."
        ) && said(&man, from, "...and you manage to crawl through."),
        "the gap's messages: {:?}",
        &man.messages[from..]
    );
    eprintln!("abyssman: through the gap to {:?}", man.position());
    for _ in 0..5 {
        man.pump_pinging(&mut ping, Duration::from_millis(200))
            .await;
    }
    man.send(scenery_option(1, 7139, 3047, 4825)).await;
    man.until_pinging(Duration::from_secs(40), "the air altar", |c| {
        c.position() == [2841, 4829, 0]
    })
    .await;
    eprintln!("abyssman: the air rift to the air altar");
    man.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// SwampToadPlugin's "remove-legs" (an item definition option handler):
/// `toadman` holds swamp toads (2150) in slots 0 and 3 and removes the legs
/// of the one in slot 3, which becomes toad's legs (2152) with the
/// plugin's message; slot 0 keeps its toad.
async fn swamp_toad_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let slot = |c: &Client, slot: i32| {
        c.containers
            .get(&93)
            .and_then(|s| s.get(&slot))
            .map(|i| i.0)
    };
    write_save(
        &players,
        "traceone",
        "toadman",
        [3222, 3218, 0],
        &[(0, 2150, 1), (3, 2150, 1)],
    );
    let mut man = enter(address, "toadman").await;
    man.until_pinging(Duration::from_secs(10), "the toads", |c| {
        slot(c, 3) == Some(2150)
    })
    .await;
    let from = man.messages.len();
    man.send(item_option1(2150, 3)).await;
    man.until_pinging(Duration::from_secs(10), "the toad's legs", |c| {
        slot(c, 3) == Some(2152)
    })
    .await;
    man.until_pinging(Duration::from_secs(5), "the plugin's message", |c| {
        c.messages[from..].iter().any(|(_, m)| {
            m == "You pull the legs off the toad. Poor toad. At least they'll grow back."
        })
    })
    .await;
    assert_eq!(slot(&man, 0), Some(2150), "slot 0 keeps its toad");
    eprintln!("toadman: removed the legs of the toad in slot 3");
    man.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// SlayerHelmCraftPlugin's anonymous "disassemble" (an item definition
/// option handler, the helm's fourth option): `helmfull` (the helm and 25
/// bronze daggers, two slots free) is told there is no space and keeps the
/// helm; `helmman` (the helm alone, in slot 2) gets the nose peg, earmuffs,
/// face mask, black mask and spiny helmet in its place.
async fn slayer_helm_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let held = |c: &Client, id: i32| {
        c.containers
            .get(&93)
            .is_some_and(|s| s.values().any(|i| i.0 == id))
    };
    let mut full = vec![(0, 13263, 1)];
    for slot in 1..26 {
        full.push((slot, 1205, 1));
    }
    write_save(&players, "traceone", "helmfull", [3222, 3218, 0], &full);
    let mut one = enter(address, "helmfull").await;
    one.until_pinging(Duration::from_secs(10), "the helm", |c| held(c, 13263))
        .await;
    let from = one.messages.len();
    one.send(item_option4(13263, 0)).await;
    one.until_pinging(Duration::from_secs(10), "no space", |c| {
        c.messages[from..]
            .iter()
            .any(|(_, m)| m == "You don't have enough inventory space.")
    })
    .await;
    assert!(held(&one, 13263), "helmfull keeps the helm");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    write_save(
        &players,
        "traceone",
        "helmman",
        [3222, 3218, 0],
        &[(2, 13263, 1)],
    );
    let mut man = enter(address, "helmman").await;
    man.until_pinging(Duration::from_secs(10), "the helm", |c| held(c, 13263))
        .await;
    let from = man.messages.len();
    man.send(item_option4(13263, 2)).await;
    man.until_pinging(Duration::from_secs(10), "the parts", |c| {
        !held(c, 13263) && [4168, 4166, 4164, 8921, 4551].iter().all(|&id| held(c, id))
    })
    .await;
    man.until_pinging(Duration::from_secs(5), "the message", |c| {
        c.messages[from..]
            .iter()
            .any(|(_, m)| m == "You dissasemble your Slayer helm.")
    })
    .await;
    eprintln!("helmman: disassembled the Slayer helm");
    man.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// Tanning (TanningProduct, TanningInterface): `tanman` trades with Ellis
/// (2824; Shops' "trade" listener answers with TanningProduct.open, the
/// interface 324), tans one cowhide into soft leather (opcode 155 on
/// button 1: a coin, "The tanner tans your cowhide.", the interface
/// closed), trades again and tans two green dragonhides with the amount
/// prompt (opcode 199 on button 5, then 2: 40 coins).
async fn tanning_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let count = |c: &Client, id: i32| {
        c.containers
            .get(&93)
            .map(|i| {
                i.values()
                    .filter(|(i, _)| *i == id)
                    .map(|(_, n)| *n)
                    .sum::<i32>()
            })
            .unwrap_or(0)
    };
    write_save(
        &players,
        "traceone",
        "tanman",
        [3274, 3196, 0],
        &[
            (0, 995, 100),
            (1, 1739, 1),
            (2, 1739, 1),
            (3, 1753, 1),
            (4, 1753, 1),
        ],
    );
    let mut one = enter(address, "tanman").await;
    one.until_pinging(Duration::from_secs(10), "the hides", |c| {
        count(c, 1753) == 2
    })
    .await;
    let ellis = |c: &Client| {
        c.npcs
            .actors
            .iter()
            .find(|(_, n)| n.type_id == 2824)
            .map(|(i, _)| *i as i32)
    };
    one.until_pinging(Duration::from_secs(15), "Ellis", |c| ellis(c).is_some())
        .await;
    let opened = one.opened.len();
    npc_action_until(&mut one, "the tanning interface", ellis, npc_option3, |c| {
        c.opened[opened..].iter().any(|(_, id)| *id == 324)
    })
    .await;
    let from = one.messages.len();
    one.send(if_button(155, 324, 1, -1)).await;
    one.until_pinging(Duration::from_secs(10), "the soft leather", |c| {
        count(c, 1741) == 1 && count(c, 1739) == 1 && count(c, 995) == 99
    })
    .await;
    one.until_pinging(Duration::from_secs(5), "the tanner's message", |c| {
        c.messages[from..]
            .iter()
            .any(|(_, m)| m == "The tanner tans your cowhide.")
    })
    .await;
    let opened = one.opened.len();
    npc_action_until(
        &mut one,
        "the tanning interface again",
        ellis,
        npc_option3,
        |c| c.opened[opened..].iter().any(|(_, id)| *id == 324),
    )
    .await;
    let from = one.messages.len();
    one.send(if_button(199, 324, 5, -1)).await;
    one.pump(Duration::from_secs(1)).await;
    one.send(frame(23, &[&2i32.to_be_bytes()])).await;
    one.until_pinging(Duration::from_secs(10), "the green leather", |c| {
        count(c, 1745) == 2 && count(c, 1753) == 0 && count(c, 995) == 59
    })
    .await;
    one.until_pinging(Duration::from_secs(5), "the tanner's message", |c| {
        c.messages[from..]
            .iter()
            .any(|(_, m)| m == "The tanner tans 2 green dragonhides for you.")
    })
    .await;
    eprintln!("tanman: tanned a cowhide and two green dragonhides at Ellis");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// YakArmourPlugin (defined by NeitiznotZone): `yakman` (Crafting 99,
/// needle, thread, three cured yak-hides) uses a hide on the needle, picks
/// the body (the TWO_OPTION dialogue's "Make 1" of the second item) and
/// gets the yak-hide body for two hides with "You make yak-hide armour.".
async fn yak_armour_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let count = |c: &Client, id: i32| {
        c.containers
            .get(&93)
            .map(|i| {
                i.values()
                    .filter(|(i, _)| *i == id)
                    .map(|(_, n)| *n)
                    .sum::<i32>()
            })
            .unwrap_or(0)
    };
    write_save_with(
        &players,
        "traceone",
        "yakman",
        [3222, 3218, 0],
        &[
            (0, 1733, 1),
            (1, 1734, 5),
            (2, 10820, 1),
            (3, 10820, 1),
            (4, 10820, 1),
        ],
        |save| {
            save["skills"][12]["static"] = Value::String("99".into());
            save["skills"][12]["dynamic"] = Value::String("99".into());
        },
    );
    let mut one = enter(address, "yakman").await;
    one.until_pinging(Duration::from_secs(10), "the hides", |c| {
        count(c, 10820) == 3
    })
    .await;
    let texts = one.texts.len();
    one.send(use_item_on_item(10820, 2, 1733, 0)).await;
    one.until_pinging(Duration::from_secs(20), "the yak dialogue", |c| {
        c.texts[texts..]
            .iter()
            .any(|(_, at, t)| *at >> 16 == 303 && t.contains("Yak-hide"))
    })
    .await;
    let from = one.messages.len();
    one.send(continue_option(303, 10)).await;
    one.until_pinging(Duration::from_secs(20), "the yak-hide body", |c| {
        count(c, 10822) == 1 && count(c, 10820) == 1
    })
    .await;
    one.until_pinging(Duration::from_secs(5), "the message", |c| {
        c.messages[from..]
            .iter()
            .any(|(_, m)| m == "You make yak-hide armour.")
    })
    .await;
    eprintln!("yakman: made a yak-hide body");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// CraftingGuildListeners (the listener kit) and TheDoorDialogues: the
/// guild door (2647) opened from the entrance tile. `guildlow` (Crafting
/// below 40) gets the Master Crafter's "only experienced crafters" line;
/// `guildbare` (Crafting 40, no apron) his "Where's your brown apron?";
/// `guildman` (Crafting 40, the brown apron worn) his welcome, and the door
/// walks him into the guild. Upstairs, the tanner's "trade" (804) opens the
/// tanning interface.
async fn crafting_guild_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let entrance = [2933, 3289, 0];
    let crafter = |name: &str, apron: bool| {
        write_save_with(&players, "traceone", name, entrance, &[], |save| {
            save["skills"][12]["static"] = Value::String("40".into());
            save["skills"][12]["dynamic"] = Value::String("40".into());
            if apron {
                save["core_data"]["equipment"] = serde_json::json!([
                    {"slot": "4", "id": "1757", "amount": "1", "charge": "1000"}
                ]);
            }
        });
    };
    let said = |c: &Client, from: usize, line: &str| {
        c.texts[from..].iter().any(|(_, _, t)| t.contains(line))
    };
    let mut ping = Instant::now();
    for (name, line) in [
        (
            "guildlow",
            "Sorry, only experienced crafters are allowed in here.",
        ),
        (
            "guildbare",
            "Where's your brown apron? You can't come in here",
        ),
        ("guildman", "Welcome to the Guild of Master Craftsmen."),
    ] {
        match name {
            "guildlow" => write_save(&players, "traceone", name, entrance, &[]),
            _ => crafter(name, name == "guildman"),
        }
        let mut one = enter(address, name).await;
        for _ in 0..5 {
            one.pump_pinging(&mut ping, Duration::from_millis(200))
                .await;
        }
        let texts = one.texts.len();
        one.send(scenery_option(1, 2647, 2933, 3289)).await;
        one.until_pinging(Duration::from_secs(15), "the Master Crafter", |c| {
            said(c, texts, line)
        })
        .await;
        if name == "guildman" {
            one.until_pinging(Duration::from_secs(15), "inside the guild", |c| {
                c.position()[1] < 3289
            })
            .await;
        } else {
            for _ in 0..5 {
                one.pump_pinging(&mut ping, Duration::from_millis(200))
                    .await;
            }
            assert_eq!(one.position(), entrance, "{name} stays outside");
        }
        eprintln!("{name}: {line} ({:?})", one.position());
        one.writer.close(1000, "logout").await.unwrap();
        tokio::time::sleep(Duration::from_secs(2)).await;
    }

    // Upstairs: the tanner's "trade".
    write_save(&players, "traceone", "guildtrade", [2933, 3286, 1], &[]);
    let mut one = enter(address, "guildtrade").await;
    let tanner = |c: &Client| {
        c.npcs
            .actors
            .iter()
            .find(|(_, n)| n.type_id == 804)
            .map(|(i, _)| *i as i32)
    };
    one.until_pinging(Duration::from_secs(15), "the tanner", |c| {
        tanner(c).is_some()
    })
    .await;
    let opened = one.opened.len();
    npc_action_until(
        &mut one,
        "the tanning interface",
        tanner,
        npc_option3,
        |c| c.opened[opened..].iter().any(|(_, id)| *id == 324),
    )
    .await;
    eprintln!("guildtrade: the tanner's trade opened the tanning interface");
    one.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// The Werewolf agility course (AgilityCourse). `wolfguest` (no ring of
/// charos) opens the Canifis trapdoor and is turned away by the werewolf
/// guard's NPC dialogue; `wolfman` (ring of charos worn, Agility and
/// Strength 99) climbs down to the course, jumps the first stepping stone
/// (the destination override walks him to the stone before it), jumps a
/// hurdle (20 experience) and rides the death slide (never failing at these
/// levels and weight: 200 experience, landing at its end).
async fn werewolf_scenario(address: std::net::SocketAddr, saves: &std::path::Path) {
    let players = saves.join("players");
    let said = |c: &Client, from: usize, line: &str| {
        c.messages[from..].iter().any(|(_, m)| m.contains(line))
    };
    let xp = |c: &Client| c.skills.get(&16).map_or(0, |(_, e)| *e);
    let trapdoor = [3543, 3463, 0];
    write_save(&players, "traceone", "wolfguest", trapdoor, &[]);
    let mut guest = enter(address, "wolfguest").await;
    let mut ping = Instant::now();
    for _ in 0..5 {
        guest
            .pump_pinging(&mut ping, Duration::from_millis(200))
            .await;
    }
    guest.send(scenery_option(1, 5131, 3543, 3462)).await;
    for _ in 0..10 {
        guest
            .pump_pinging(&mut ping, Duration::from_millis(200))
            .await;
    }
    let texts = guest.texts.len();
    guest.send(scenery_option(1, 5132, 3543, 3462)).await;
    guest
        .until_pinging(Duration::from_secs(15), "the guard's refusal", |c| {
            c.texts[texts..]
                .iter()
                .any(|(_, _, t)| t.contains("You can't go down there, human."))
        })
        .await;
    assert_eq!(guest.position(), trapdoor, "wolfguest stays above");
    eprintln!("wolfguest: turned away by the werewolf guard");
    guest.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    let wolfman = |at: [i32; 3]| {
        write_save_with(&players, "traceone", "wolfman", at, &[], |save| {
            save["core_data"]["equipment"] = serde_json::json!([
                {"slot": "12", "id": "4202", "amount": "1", "charge": "1000"}
            ]);
            for skill in [2, 16] {
                save["skills"][skill]["static"] = Value::String("99".into());
                save["skills"][skill]["dynamic"] = Value::String("99".into());
            }
            // tutorial:complete: Skills.addExperience caps the experience
            // of an unfinished tutorial at 175.
            save.as_object_mut()
                .unwrap()
                .entry("attributes")
                .or_insert_with(|| Value::Array(vec![]))
                .as_array_mut()
                .unwrap()
                .push(
                    serde_json::json!({"key": "tutorial:complete", "type": "bool", "value": true}),
                );
        });
    };
    wolfman(trapdoor);
    let mut man = enter_welcomed(address, "wolfman", 0).await;
    for _ in 0..5 {
        man.pump_pinging(&mut ping, Duration::from_millis(200))
            .await;
    }
    man.send(scenery_option(1, 5131, 3543, 3462)).await;
    for _ in 0..10 {
        man.pump_pinging(&mut ping, Duration::from_millis(200))
            .await;
    }
    man.send(scenery_option(1, 5132, 3543, 3462)).await;
    man.until_pinging(Duration::from_secs(15), "the course below", |c| {
        c.position() == [3549, 9865, 0]
    })
    .await;
    eprintln!("wolfman: down the trapdoor to {:?}", man.position());
    man.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // The first stepping stone (index 1): the override's destination is
    // the stone before it.
    wolfman([3538, 9871, 0]);
    let mut man = enter_welcomed(address, "wolfman", 0).await;
    for _ in 0..5 {
        man.pump_pinging(&mut ping, Duration::from_millis(200))
            .await;
    }
    man.send(scenery_option(1, 35996, 3538, 9875)).await;
    man.until_pinging(Duration::from_secs(20), "the stepping stone", |c| {
        c.position() == [3538, 9875, 0]
    })
    .await;
    eprintln!("wolfman: over the first stepping stone");
    man.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // A hurdle from its south side.
    wolfman([3539, 9890, 0]);
    let mut man = enter_welcomed(address, "wolfman", 0).await;
    for _ in 0..5 {
        man.pump_pinging(&mut ping, Duration::from_millis(200))
            .await;
    }
    let before = xp(&man);
    man.send(scenery_option(1, 5133, 3539, 9893)).await;
    man.until_pinging(Duration::from_secs(20), "over the hurdle", |c| {
        c.position()[1] > 9893 && xp(c) > before
    })
    .await;
    assert_eq!(xp(&man) - before, 20, "the hurdle's experience");
    eprintln!("wolfman: over the hurdle to {:?}", man.position());
    man.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // The death slide.
    wolfman([3528, 9908, 0]);
    let mut man = enter_welcomed(address, "wolfman", 0).await;
    for _ in 0..5 {
        man.pump_pinging(&mut ping, Duration::from_millis(200))
            .await;
    }
    let before = xp(&man);
    let from = man.messages.len();
    man.send(scenery_option(1, 5139, 3528, 9911)).await;
    man.until_pinging(Duration::from_secs(40), "the end of the death slide", |c| {
        c.position() == [3528, 9873, 0] && xp(c) > before
    })
    .await;
    assert_eq!(xp(&man) - before, 200, "the death slide's experience");
    assert!(
        said(
            &man,
            from,
            "You bravely cling on to the death slide by your teeth ..."
        ) && said(&man, from, ".. and land safely on your feet."),
        "the death slide's messages: {:?}",
        &man.messages[from..]
    );
    eprintln!("wolfman: down the death slide");
    man.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/// Runecrafting's essence mine (RunecraftingPlugin, EssenceTeleport, the
/// mine's MiningListener). Both characters are regular players (accounts
/// stored with rights 0; an administrator passes the quest gate, as in the
/// original). `rcnovice` (Rune Mysteries not finished) uses Aubury's
/// Teleport and is refused with the plugin's message; `rcman` (Rune
/// Mysteries at stage 100, a bronze pickaxe) is sent to one of the seven
/// mine locations, mines rune essence from the nearest rock (5 experience
/// each) and takes the nearest exit portal back to Aubury.
async fn runecrafting_scenario(
    address: std::net::SocketAddr,
    saves: &std::path::Path,
    accounts: Option<&Arc<dyn rs09_server::auth::storage::AccountStorage>>,
) {
    let players = saves.join("players");
    let Some(accounts) = accounts else {
        eprintln!("SKIPPED: runecrafting's regular players need their accounts in-process");
        return;
    };
    for name in ["rcnovice", "rcman"] {
        let mut account = rs09_server::auth::account::UserAccountInfo::create_default(0);
        account.username = name.into();
        account.rights = 0;
        accounts.store(account.shared()).expect("a regular account");
    }
    let said =
        |c: &Client, from: usize, line: &str| c.messages[from..].iter().any(|(_, m)| m == line);
    let amount = |c: &Client, id: i32| -> i32 {
        c.containers
            .get(&93)
            .map(|slots| {
                slots
                    .values()
                    .filter(|(item, _)| *item == id)
                    .map(|(_, amount)| *amount)
                    .sum()
            })
            .unwrap_or(0)
    };
    let aubury = |c: &Client| {
        c.npcs
            .actors
            .iter()
            .find(|(_, n)| n.type_id == 553)
            .map(|(i, _)| *i as i32)
    };
    let shop = [3253, 3401, 0];
    write_save(&players, "traceone", "rcnovice", shop, &[]);
    let mut novice = enter(address, "rcnovice").await;
    novice
        .until(Duration::from_secs(15), "Aubury in view", |c| {
            aubury(c).is_some()
        })
        .await;
    let from = novice.messages.len();
    npc_action_until(
        &mut novice,
        "the quest's refusal",
        aubury,
        |index| npc_option(4, index),
        |c| {
            said(
                c,
                from,
                "You need to finish the Rune Mysteries Quest in order to do this.",
            )
        },
    )
    .await;
    assert_eq!(novice.position()[2], 0);
    assert!(novice.position()[1] < 4000, "rcnovice stays in Varrock");
    novice.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    write_save_with(
        &players,
        "traceone",
        "rcman",
        shop,
        // A bronze pickaxe, the air and water talismans, two water runes,
        // two pure essence, a silver tiara, a small pouch and three more
        // pure essence; a binding necklace worn.
        &[
            (0, 1265, 1),
            (1, 1438, 1),
            (2, 1444, 1),
            (3, 555, 2),
            (4, 7936, 1),
            (5, 7936, 1),
            (6, 5525, 1),
            (7, 5509, 1),
            (8, 7936, 1),
            (9, 7936, 1),
            (10, 7936, 1),
        ],
        |save| {
            // Runecrafting level 6 (mist runes' level). The experience
            // stays low: before the tutorial is complete addExperience caps
            // a skill at 175.
            save["skills"][20]["experience"] = Value::String("0.0".into());
            save["skills"][20]["static"] = Value::String("6".into());
            save["skills"][20]["dynamic"] = Value::String("6".into());
            save["core_data"]["equipment"] = serde_json::json!([
                {"slot": "2", "id": "5521", "amount": "1", "charge": "1000"}
            ]);
            save["skills"][14]["experience"] = Value::String("0.0".into());
            // Rune Mysteries (quest index 27) complete.
            save["quests"]["questStages"] =
                serde_json::json!([{"questId": "27", "questStage": "100"}]);
        },
    );
    let mut man = enter(address, "rcman").await;
    man.until(Duration::from_secs(15), "Aubury in view", |c| {
        aubury(c).is_some()
    })
    .await;
    let mine = [
        [2911, 4832, 0],
        [2913, 4837, 0],
        [2930, 4850, 0],
        [2894, 4811, 0],
        [2896, 4845, 0],
        [2922, 4820, 0],
        [2931, 4813, 0],
    ];
    npc_action_until(
        &mut man,
        "Aubury's teleport",
        aubury,
        |index| npc_option(4, index),
        |c| mine.contains(&c.position()),
    )
    .await;
    let at = man.position();
    eprintln!("rcman: Aubury's teleport to {at:?}");
    let nearest = |tiles: &[[i32; 2]]| {
        *tiles
            .iter()
            .min_by_key(|t| (t[0] - at[0]).abs().max((t[1] - at[1]).abs()))
            .unwrap()
    };
    let rock = nearest(&[[2891, 4847], [2893, 4812], [2925, 4848], [2927, 4814]]);
    let portal = nearest(&[[2885, 4850], [2889, 4813], [2932, 4854], [2933, 4815]]);
    let mining = |c: &Client| c.skills.get(&14).map(|s| s.1).unwrap_or(0);
    // The teleport's lock (four ticks from the cast) outlasts the arrival.
    let mut ping = Instant::now();
    for _ in 0..15 {
        man.pump_pinging(&mut ping, Duration::from_millis(200))
            .await;
    }
    man.send(scenery_option(1, 2491, rock[0], rock[1])).await;
    man.until_pinging(Duration::from_secs(60), "two rune essence", |c| {
        amount(c, 1436) >= 2
    })
    .await;
    let mined = amount(&man, 1436);
    assert!(mining(&man) >= 5 * mined, "5 experience per essence");
    man.send(scenery_option(1, 2492, portal[0], portal[1]))
        .await;
    man.until_pinging(Duration::from_secs(40), "the portal back to Aubury", |c| {
        c.position() == shop
    })
    .await;
    assert!(amount(&man, 1436) >= mined, "the essence is kept");
    man.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    // The air ruins south of Falador: the talisman used on the ruins (a
    // varbit-607 morph of scenery 2452), then craft-rune at the altar.
    let ruins = [2984, 3291];
    let saved = players.join("rcman.json");
    let mut save: Value = serde_json::from_str(&std::fs::read_to_string(&saved).unwrap()).unwrap();
    save["core_data"]["location"] = Value::String("2983,3289,0".into());
    std::fs::write(&saved, serde_json::to_string(&save).unwrap()).unwrap();
    let mut man = enter(address, "rcman").await;
    assert_eq!(amount(&man, 1436), mined, "the essence survives the logout");
    let talisman = man
        .containers
        .get(&93)
        .and_then(|slots| slots.iter().find(|(_, (item, _))| *item == 1438))
        .map(|(slot, _)| *slot)
        .expect("the air talisman");
    let runecrafting = |c: &Client| c.skills.get(&20).map(|s| s.1).unwrap_or(0);
    let base = runecrafting(&man);
    assert_eq!(base, 0, "the saved Runecrafting experience");
    let mut ping = Instant::now();
    for _ in 0..10 {
        man.pump_pinging(&mut ping, Duration::from_millis(200))
            .await;
    }
    let from = man.messages.len();
    man.send(use_with_scenery(1438, talisman, 2452, ruins[0], ruins[1]))
        .await;
    man.until_pinging(Duration::from_secs(30), "the air altar", |c| {
        c.position() == [2841, 4829, 0]
    })
    .await;
    assert!(
        said(
            &man,
            from,
            "You hold the Air talisman towards the mysterious ruins."
        ),
        "the ruins' message: {:?}",
        &man.messages[from..]
    );
    for _ in 0..5 {
        man.pump_pinging(&mut ping, Duration::from_millis(200))
            .await;
    }
    let from = man.messages.len();
    man.send(scenery_option(1, 2478, 2843, 4833)).await;
    man.until_pinging(Duration::from_secs(30), "air runes", |c| {
        amount(c, 556) >= mined
    })
    .await;
    assert_eq!(
        amount(&man, 556),
        mined,
        "one air rune per rune essence at level 6"
    );
    assert_eq!(amount(&man, 7936), 5, "the pure essence is kept for later");
    assert_eq!(amount(&man, 1436), 0, "the essence is bound");
    assert!(said(
        &man,
        from,
        "You bind the temple's power into air runes."
    ));
    assert_eq!(
        runecrafting(&man) - base,
        5 * mined,
        "5 experience per essence (skill log {:?}, skills {:?})",
        man.skill_log
            .iter()
            .filter(|e| e.1 == 20)
            .collect::<Vec<_>>(),
        man.skills.get(&20)
    );
    let slot_of = |c: &Client, id: i32| -> i32 {
        c.containers
            .get(&93)
            .and_then(|slots| slots.iter().find(|(_, (item, _))| *item == id))
            .map(|(slot, _)| *slot)
            .unwrap_or_else(|| panic!("item {id} in the inventory"))
    };
    // The craft's lock (four ticks) outlasts the runes.
    for _ in 0..15 {
        man.pump_pinging(&mut ping, Duration::from_millis(200))
            .await;
    }

    // RunePouchPlugin: "Fill" puts three of the five pure essence in the
    // small pouch ("full" once its three places are taken); "Check".
    let from = man.messages.len();
    man.send(item_option1(5509, slot_of(&man, 5509))).await;
    man.until_pinging(Duration::from_secs(10), "the pouch filled", |c| {
        amount(c, 7936) == 2
    })
    .await;
    assert!(
        said(&man, from, "Your pouch is full."),
        "{:?}",
        &man.messages[from..]
    );
    man.send(item_option3(5509, slot_of(&man, 5509))).await;
    man.until_pinging(Duration::from_secs(10), "the pouch checked", |c| {
        said(c, from, "This pouch has space for 0 more essence.")
    })
    .await;

    // CombinationRunePlugin: the water talisman on the air altar binds the
    // pure essence and the water runes into mist runes; the binding
    // necklace makes every one succeed (8 experience each).
    let before = runecrafting(&man);
    let from = man.messages.len();
    man.send(use_with_scenery(
        1444,
        slot_of(&man, 1444),
        2478,
        2843,
        4833,
    ))
    .await;
    man.until_pinging(Duration::from_secs(30), "mist runes", |c| {
        amount(c, 4695) >= 2
    })
    .await;
    assert_eq!(amount(&man, 4695), 2, "two mist runes");
    assert_eq!(amount(&man, 1444), 0, "the water talisman is used up");
    assert_eq!(amount(&man, 555), 0, "the water runes are bound");
    assert_eq!(amount(&man, 7936), 0, "the pure essence is bound");
    assert_eq!(amount(&man, 556), mined, "the air runes are kept");
    assert_eq!(
        runecrafting(&man) - before,
        16,
        "8 experience per mist rune"
    );
    // RuneCraftPulse.combine sends no message.
    assert!(
        !said(&man, from, "You bind the temple's power into air runes."),
        "the combination is not a craft"
    );
    for _ in 0..15 {
        man.pump_pinging(&mut ping, Duration::from_millis(200))
            .await;
    }

    // TalismanEnchantingListener: the silver tiara on the air altar binds
    // the air talisman into an air tiara (25 experience).
    let before = runecrafting(&man);
    let from = man.messages.len();
    man.send(use_with_scenery(
        5525,
        slot_of(&man, 5525),
        2478,
        2843,
        4833,
    ))
    .await;
    man.until_pinging(Duration::from_secs(30), "the air tiara", |c| {
        amount(c, 5527) == 1
    })
    .await;
    assert_eq!(amount(&man, 5525), 0, "the silver tiara is used up");
    assert_eq!(amount(&man, 1438), 0, "the air talisman is used up");
    assert_eq!(
        runecrafting(&man) - before,
        25,
        "the air tiara's experience"
    );
    assert!(
        said(
            &man,
            from,
            "You bind the power of the talisman into your tiara."
        ),
        "the enchanting message: {:?}",
        &man.messages[from..]
    );
    for _ in 0..15 {
        man.pump_pinging(&mut ping, Duration::from_millis(200))
            .await;
    }
    // "Empty" gives the three back (with the original's "no essence left"
    // message, sent whenever the inventory has room for all of them).
    let from = man.messages.len();
    man.send(item_option2(5509, slot_of(&man, 5509))).await;
    man.until_pinging(Duration::from_secs(10), "the pouch emptied", |c| {
        amount(c, 7936) == 3
    })
    .await;
    assert!(said(&man, from, "Your pouch has no essence left in it."));
    man.send(item_option3(5509, slot_of(&man, 5509))).await;
    man.until_pinging(Duration::from_secs(10), "the empty pouch checked", |c| {
        said(c, from, "This pouch has space for 3 more essence.")
    })
    .await;
    man.send(scenery_option(1, 2465, 2841, 4828)).await;
    man.until_pinging(Duration::from_secs(30), "the portal out", |c| {
        c.position() == [2983, 3292, 0]
    })
    .await;
    man.writer.close(1000, "logout").await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
    eprintln!("runecrafting: the scenario passed");
}
