//! Bounded cache, account validation and native world-session stream transport.
use crate::{
    auth::{
        Authenticator, Clock,
        admission::{self, Decision},
    },
    catalog::Catalog,
    config::Configuration,
};
use bytes::Bytes;
use rs09_game_core::random::JavaRandom;
use rs09_net::{Chunk, Reader, Writer};
use rs09_protocol::{
    lobby::{self, World},
    login::{self, AuthResponse, RsaKey},
    session::{Decoder, Incoming, login_handshake_reply},
};
use std::{
    collections::HashMap,
    io,
    net::{IpAddr, SocketAddr},
    sync::{
        Arc, Mutex,
        atomic::{AtomicU8, AtomicU64, AtomicUsize, Ordering},
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tokio::{
    net::TcpListener,
    sync::{OwnedSemaphorePermit, Semaphore, mpsc, watch},
    task::JoinSet,
    time::timeout,
};

/// How long [`Service::listen`] waits after a failed `accept` before it
/// accepts again (a full descriptor table fails at once until one closes).
const ACCEPT_BACKOFF: Duration = Duration::from_millis(100);

#[derive(Clone)]
pub struct Config {
    pub max_connections: usize,
    /// The most open connections from one address (`0`: no limit). Loopback
    /// addresses are not counted: local tools and tests share them. A
    /// deviation from the original, which limits only accounts per address.
    pub max_connections_per_ip: usize,
    /// Wrong-password logins one address may make in
    /// [`Config::failed_login_window`] before its logins are answered
    /// `LoginLimitExceeded` without a password check, until the window
    /// ends (`0`: no limit). Loopback addresses are not counted. A deviation
    /// from the original, which has no such limit.
    pub max_failed_logins_per_ip: u32,
    pub failed_login_window: Duration,
    pub pending_requests: usize,
    pub pending_replies: usize,
    pub outgoing_bytes: usize,
    pub compute_jobs: usize,
    pub auth_jobs: usize,
    pub authenticator: Option<Arc<Authenticator>>,
    pub auth_clock: Arc<Clock>,
    pub startup: Option<Arc<Configuration>>,
    pub world: Option<Arc<dyn crate::world::session::World>>,
    pub max_ingress: usize,
    pub read_timeout: Duration,
    pub write_timeout: Duration,
    pub worlds: Vec<World>,
    pub world_stamp: i32,
    pub login_key: RsaKey,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            max_connections: 2048,
            max_connections_per_ip: 32,
            max_failed_logins_per_ip: 10,
            failed_login_window: Duration::from_secs(300),
            pending_requests: 40,
            pending_replies: 8,
            outgoing_bytes: 32 * 1024 * 1024,
            compute_jobs: 8,
            auth_jobs: 4,
            authenticator: None,
            auth_clock: Arc::new(wall_clock),
            startup: None,
            world: None,
            max_ingress: 64 * 1024,
            read_timeout: Duration::from_secs(60),
            write_timeout: Duration::from_secs(15),
            worlds: vec![World::default()],
            world_stamp: 1,
            login_key: RsaKey::reference_private(),
        }
    }
}
pub fn wall_clock() -> i64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(time) => time.as_millis() as i64,
        Err(error) => (error.duration().as_nanos().div_ceil(1_000_000) as i64).wrapping_neg(),
    }
}
#[derive(Default)]
pub struct Metrics {
    pub active: AtomicUsize,
    pub accepted: AtomicU64,
    pub rejected: AtomicU64,
    pub requests: AtomicU64,
    pub replies: AtomicU64,
    pub sent_bytes: AtomicU64,
    pub queued_bytes: AtomicUsize,
    pub peak_queued_bytes: AtomicUsize,
    pub failed: AtomicU64,
    pub login_packets: AtomicU64,
    pub account_checks: AtomicU64,
    pub accounts_verified: AtomicU64,
    pub metadata_prepared: AtomicU64,
    pub accounts_rejected: AtomicU64,
    pub auth_waiters: AtomicUsize,
    pub accept_errors: AtomicU64,
}
pub struct Service {
    pub catalog: Arc<Catalog>,
    pub metrics: Arc<Metrics>,
    config: Config,
    slots: Arc<Semaphore>,
    compute: Arc<Semaphore>,
    authentication: Arc<Semaphore>,
    outgoing: Arc<Semaphore>,
    rng: Mutex<JavaRandom>,
    per_ip: Arc<AddressCounts>,
    failed_logins: Mutex<FailedLoginTable>,
}
pub struct Running {
    pub tcp: SocketAddr,
    pub websocket: Option<SocketAddr>,
    stop: watch::Sender<bool>,
    task: tokio::task::JoinHandle<io::Result<()>>,
    pub service: Arc<Service>,
}
impl Running {
    pub async fn shutdown(self) -> io::Result<()> {
        let _ = self.stop.send(true);
        self.task.await.map_err(io::Error::other)?
    }
}
impl Service {
    pub fn new(catalog: Arc<Catalog>, config: Config, seed: i64) -> io::Result<Arc<Self>> {
        if config.max_connections == 0
            || config.max_connections > Semaphore::MAX_PERMITS
            || config.compute_jobs == 0
            || config.compute_jobs > Semaphore::MAX_PERMITS
            || config.auth_jobs == 0
            || config.auth_jobs > Semaphore::MAX_PERMITS
            || config.compute_jobs.checked_add(config.auth_jobs).is_none()
            || config.pending_requests == 0
            || config.pending_requests > Semaphore::MAX_PERMITS
            || config.pending_replies == 0
            || config.pending_replies > Semaphore::MAX_PERMITS
            || config.outgoing_bytes < 1_010_000
            || config.outgoing_bytes > u32::MAX as usize
            || config.outgoing_bytes > Semaphore::MAX_PERMITS
            || config.max_ingress < 4096
        {
            return Err(io::Error::other("invalid server resource limits"));
        }
        Ok(Arc::new(Self {
            catalog,
            metrics: Arc::new(Metrics::default()),
            slots: Arc::new(Semaphore::new(config.max_connections)),
            compute: Arc::new(Semaphore::new(config.compute_jobs)),
            authentication: Arc::new(Semaphore::new(config.auth_jobs)),
            outgoing: Arc::new(Semaphore::new(config.outgoing_bytes)),
            rng: Mutex::new(JavaRandom::new(seed)),
            per_ip: Arc::default(),
            failed_logins: Mutex::default(),
            config,
        }))
    }
    /// A place for one more connection from `address`, or `None` when that
    /// address already holds [`Config::max_connections_per_ip`].
    fn admit_address(&self, address: IpAddr) -> Option<AddressSlot> {
        let limit = self.config.max_connections_per_ip;
        let address = address.to_canonical();
        if limit == 0 || address.is_loopback() {
            return Some(AddressSlot(None));
        }
        let mut counts = self.per_ip.lock().unwrap_or_else(|e| e.into_inner());
        let count = counts.entry(address).or_insert(0);
        if *count >= limit {
            return None;
        }
        *count += 1;
        Some(AddressSlot(Some((Arc::clone(&self.per_ip), address))))
    }
    /// Whether `address` used up its wrong-password logins in the current
    /// window ([`Config::max_failed_logins_per_ip`]).
    fn login_blocked(&self, address: IpAddr, now: Instant) -> bool {
        let limit = self.config.max_failed_logins_per_ip;
        let address = address.to_canonical();
        if limit == 0 || address.is_loopback() {
            return false;
        }
        let failures = self.failed_logins.lock().unwrap_or_else(|e| e.into_inner());
        failures.entries.get(&address).is_some_and(|entry| {
            now.duration_since(entry.since) < self.config.failed_login_window
                && entry.count >= limit
        })
    }
    /// Counts one wrong-password login from `address`.
    fn login_failed(&self, address: IpAddr, now: Instant) {
        let address = address.to_canonical();
        if self.config.max_failed_logins_per_ip == 0 || address.is_loopback() {
            return;
        }
        let window = self.config.failed_login_window;
        let mut failures = self.failed_logins.lock().unwrap_or_else(|e| e.into_inner());
        failures.fail(address, now, window);
    }
    pub fn startup_configuration(&self) -> Option<&Configuration> {
        self.config.startup.as_deref()
    }
    pub async fn start(
        self: &Arc<Self>,
        tcp: SocketAddr,
        websocket: Option<SocketAddr>,
    ) -> io::Result<Running> {
        let tcp_listener = TcpListener::bind(tcp).await?;
        let tcp = tcp_listener.local_addr()?;
        let ws_listener = if let Some(address) = websocket {
            Some(TcpListener::bind(address).await?)
        } else {
            None
        };
        let websocket = ws_listener
            .as_ref()
            .map(TcpListener::local_addr)
            .transpose()?;
        let (stop, receiver) = watch::channel(false);
        let service = Arc::clone(self);
        let task = tokio::spawn(async move {
            let mut workers = JoinSet::new();
            workers.spawn(Arc::clone(&service).listen(tcp_listener, false, receiver.clone()));
            if let Some(listener) = ws_listener {
                workers.spawn(Arc::clone(&service).listen(listener, true, receiver));
            }
            while let Some(result) = workers.join_next().await {
                result.map_err(io::Error::other)??;
            }
            Ok(())
        });
        Ok(Running {
            tcp,
            websocket,
            stop,
            task,
            service: Arc::clone(self),
        })
    }
    async fn listen(
        self: Arc<Self>,
        listener: TcpListener,
        websocket: bool,
        mut stop: watch::Receiver<bool>,
    ) -> io::Result<()> {
        let mut sessions = JoinSet::new();
        loop {
            tokio::select! {
                changed = stop.changed()=>{let _ = changed; break;},
                Some(_) = sessions.join_next(), if !sessions.is_empty()=>{},
                accepted = listener.accept()=>{
                    // An accept error (out of file descriptors, a connection
                    // reset before it was taken, ...) concerns that one
                    // connection: returning would drop `sessions` and with it
                    // every connected player. Back off briefly and go on.
                    let (socket, peer) = match accepted {
                        Ok(accepted) => accepted,
                        Err(error) => {
                            self.metrics.accept_errors.fetch_add(1, Ordering::Relaxed);
                            eprintln!("[transport] accept failed: {error}");
                            tokio::time::sleep(ACCEPT_BACKOFF).await;
                            continue;
                        }
                    };
                    let Some(address) = self.admit_address(peer.ip()) else {
                        self.metrics.rejected.fetch_add(1, Ordering::Relaxed); continue;
                    };
                    let Ok(slot) = Arc::clone(&self.slots).try_acquire_owned() else {
                        self.metrics.rejected.fetch_add(1, Ordering::Relaxed); continue;
                    };
                    let service = Arc::clone(&self);
                    sessions.spawn(async move {
                        service.metrics.accepted.fetch_add(1, Ordering::Relaxed);
                        service.metrics.active.fetch_add(1, Ordering::Relaxed);
                        let active = Active {metrics: Arc::clone(&service.metrics), _slot: slot, _address: address};
                        if let Ok(Ok((reader, writer))) = timeout(Duration::from_secs(10),
                            rs09_net::accept(socket, websocket, service.config.max_ingress)).await
                            && service.connection(reader, writer, peer).await.is_err() {
                                service.metrics.failed.fetch_add(1, Ordering::Relaxed);
                            }
                        drop(active);
                    });
                }
            }
        }
        sessions.abort_all();
        while sessions.join_next().await.is_some() {}
        Ok(())
    }
    async fn connection(
        self: &Arc<Self>,
        reader: Reader,
        writer: Writer,
        peer: SocketAddr,
    ) -> io::Result<()> {
        let (requests, queue) = mpsc::channel(self.config.pending_requests);
        let (replies, output) = mpsc::channel(self.config.pending_replies);
        let key = Arc::new(AtomicU8::new(0));
        tokio::select! {
            result = self.read_loop(reader, requests, replies.clone(), Arc::clone(&key), peer)=>result,
            result = self.compute_loop(queue, replies, key)=>result,
            result = self.write_loop(writer, output)=>result,
        }
    }
    async fn enqueue(
        &self,
        replies: &mpsc::Sender<Envelope>,
        bytes: Bytes,
        close: Option<(u16, String)>,
    ) -> io::Result<()> {
        let weight = bytes.len();
        let permit = timeout(
            self.config.write_timeout,
            Arc::clone(&self.outgoing)
                .acquire_many_owned(u32::try_from(weight).map_err(io::Error::other)?),
        )
        .await
        .map_err(|_| io::Error::other("outgoing byte budget timed out"))?
        .map_err(io::Error::other)?;
        let queued = self
            .metrics
            .queued_bytes
            .fetch_add(weight, Ordering::Relaxed)
            + weight;
        self.metrics
            .peak_queued_bytes
            .fetch_max(queued, Ordering::Relaxed);
        let message = Envelope {
            bytes,
            close,
            _budget: Budget {
                metrics: Arc::clone(&self.metrics),
                weight,
                _permit: permit,
            },
        };
        replies
            .send(message)
            .await
            .map_err(|_| io::ErrorKind::BrokenPipe.into())
    }
    async fn read_loop(
        &self,
        mut reader: Reader,
        requests: mpsc::Sender<rs09_protocol::js5::Request>,
        replies: mpsc::Sender<Envelope>,
        key: Arc<AtomicU8>,
        peer: SocketAddr,
    ) -> io::Result<()> {
        let mut decoder = Decoder::new(self.config.max_ingress, 32767);
        let mut server_key = 0;
        loop {
            match timeout(self.config.read_timeout, reader.read())
                .await
                .map_err(|_| io::Error::other("read timed out"))??
            {
                Chunk::Closed => return Ok(()),
                Chunk::Text => {
                    self.enqueue(
                        &replies,
                        Bytes::new(),
                        Some((1003, "Binary frames only".to_owned())),
                    )
                    .await?;
                    return std::future::pending().await;
                }
                Chunk::Binary(bytes) => decoder.push(&bytes).map_err(io::Error::other)?,
            }
            while let Some(packet) = decoder.next_packet().map_err(io::Error::other)? {
                match packet {
                    Incoming::CacheHandshake { revision } => {
                        if revision != 530 {
                            self.enqueue(
                                &replies,
                                Bytes::new(),
                                Some((1000, "Revision mismatch".to_owned())),
                            )
                            .await?;
                            return std::future::pending().await;
                        }
                        self.enqueue(&replies, Bytes::from_static(&[0]), None)
                            .await?;
                    }
                    Incoming::LoginHandshake { .. } => {
                        let seed = self
                            .rng
                            .lock()
                            .map_err(|_| io::Error::other("handshake RNG poisoned"))?
                            .next_i64();
                        server_key = seed;
                        self.enqueue(
                            &replies,
                            Bytes::copy_from_slice(&login_handshake_reply(seed)),
                            None,
                        )
                        .await?;
                    }
                    Incoming::WorldList { stamp } => {
                        let data =
                            lobby::world_list(&self.config.worlds, self.config.world_stamp, stamp)
                                .map_err(io::Error::other)?;
                        self.enqueue(&replies, data.into(), None).await?;
                    }
                    Incoming::CacheRequest(request) => {
                        self.metrics.requests.fetch_add(1, Ordering::Relaxed);
                        requests
                            .send(request)
                            .await
                            .map_err(|_| io::ErrorKind::BrokenPipe)?;
                    }
                    Incoming::CacheKey {
                        key: value,
                        valid_padding,
                    } => {
                        key.store(value, Ordering::Relaxed);
                        if !valid_padding {
                            self.enqueue(
                                &replies,
                                Bytes::new(),
                                Some((1000, "Invalid cache control".to_owned())),
                            )
                            .await?;
                            return std::future::pending().await;
                        }
                    }
                    Incoming::LoginPacket(packet) => {
                        self.metrics.login_packets.fetch_add(1, Ordering::Relaxed);
                        // RSA shares bounded compute admission with cold cache work.
                        let permit = Arc::clone(&self.compute)
                            .acquire_owned()
                            .await
                            .map_err(io::Error::other)?;
                        let key = self.config.login_key.clone();
                        let world = self.config.world.clone();
                        let parsed = tokio::task::spawn_blocking(move || {
                            let _permit = permit;
                            login::decode(&packet, &key, |name| {
                                world.as_ref().is_some_and(|w| w.is_online(name))
                            })
                        })
                        .await
                        .map_err(io::Error::other)?;
                        let prepared = if parsed.response == AuthResponse::Success
                            && self.login_blocked(peer.ip(), Instant::now())
                        {
                            Err(AuthResponse::LoginLimitExceeded)
                        } else if parsed.response == AuthResponse::Success {
                            if let Some(auth) = self.config.authenticator.clone() {
                                // Separate admission prevents password/SQL work from
                                // occupying the cache/RSA permit pool or socket workers.
                                self.metrics.auth_waiters.fetch_add(1, Ordering::Relaxed);
                                let waiting = AuthWaiting(Arc::clone(&self.metrics));
                                let permit = Arc::clone(&self.authentication)
                                    .acquire_owned()
                                    .await
                                    .map_err(io::Error::other)?;
                                drop(waiting);
                                // Failures recorded while this login waited count too.
                                if self.login_blocked(peer.ip(), Instant::now()) {
                                    drop(permit);
                                    Err(AuthResponse::LoginLimitExceeded)
                                } else {
                                    let clock = Arc::clone(&self.config.auth_clock);
                                    let metrics = Arc::clone(&self.metrics);
                                    tokio::task::spawn_blocking(move || {
                                        let _permit = permit;
                                        metrics.account_checks.fetch_add(1, Ordering::Relaxed);
                                        let decision = admission::check(parsed, &auth, &*clock);
                                        match decision {
                                            Decision::Ready(authenticated) => {
                                                metrics
                                                    .accounts_verified
                                                    .fetch_add(1, Ordering::Relaxed);
                                                match crate::player::prepare(authenticated, clock) {
                                                    Ok(prepared) => {
                                                        metrics
                                                            .metadata_prepared
                                                            .fetch_add(1, Ordering::Relaxed);
                                                        Ok(prepared)
                                                    }
                                                    Err(_) => Err(AuthResponse::UnexpectedError),
                                                }
                                            }
                                            Decision::Reply(response) => {
                                                metrics
                                                    .accounts_rejected
                                                    .fetch_add(1, Ordering::Relaxed);
                                                Err(response)
                                            }
                                        }
                                    })
                                    .await
                                    .unwrap_or(Err(AuthResponse::UnexpectedError))
                                    .inspect_err(|response| {
                                        if *response == AuthResponse::InvalidCredentials {
                                            self.login_failed(peer.ip(), Instant::now());
                                        }
                                    })
                                }
                            } else {
                                Err(AuthResponse::LoginServerOffline)
                            }
                        } else {
                            Err(parsed.response)
                        };
                        let mut initial = decoder.into_buffered();
                        let joined = match prepared {
                            Ok(prepared) => {
                                if let Some(world) = &self.config.world {
                                    let mut admission = world.enter_from(prepared, Some(peer.ip()));
                                    loop {
                                        tokio::select! {
                                            result=&mut admission=>break result,
                                            chunk=timeout(self.config.read_timeout,reader.read())=>{
                                                match chunk.map_err(|_|io::Error::other("world admission read timed out"))?? {
                                                    Chunk::Closed=>return Ok(()),
                                                    Chunk::Text=>return Err(io::Error::other("binary world frames required")),
                                                    Chunk::Binary(bytes)=>{
                                                        if initial.len().checked_add(bytes.len()).is_none_or(|n|n>self.config.max_ingress){return Err(io::Error::other("world admission ingress exceeds limit"));}
                                                        initial.extend_from_slice(&bytes);
                                                    }
                                                }
                                            }
                                        }
                                    }
                                } else {
                                    Err(AuthResponse::LoginServerOffline)
                                }
                            }
                            Err(response) => Err(response),
                        };
                        let response = match joined {
                            Ok(joined) => {
                                self.enqueue(
                                    &replies,
                                    login::reply(
                                        AuthResponse::Success,
                                        joined.rights,
                                        joined.index,
                                        0,
                                    )
                                    .into(),
                                    None,
                                )
                                .await?;
                                return self.world_loop(reader, initial, replies, joined).await;
                            }
                            Err(AuthResponse::Success) => AuthResponse::UnexpectedError,
                            Err(response) => response,
                        };
                        self.enqueue(
                            &replies,
                            login::reply(response, 0, 0, server_key).into(),
                            Some((1000, "Login ended".to_owned())),
                        )
                        .await?;
                        return std::future::pending().await;
                    }
                    Incoming::Registry(request) => {
                        let reply = self.registry(request).await?;
                        if let Some(reply) = reply {
                            self.enqueue(&replies, Bytes::copy_from_slice(&[reply.id()]), None)
                                .await?;
                        }
                    }
                    Incoming::Disconnect => {
                        self.enqueue(
                            &replies,
                            Bytes::new(),
                            Some((1000, "Disconnected".to_owned())),
                        )
                        .await?;
                        return std::future::pending().await;
                    }
                    Incoming::CacheControl { .. } => {}
                }
            }
        }
    }
    /// AccountRegister: opcode 147 answers at once; 186 and 36 use the
    /// account workers, as a login's check does. `None` sends nothing.
    async fn registry(
        &self,
        request: rs09_protocol::registry::Request,
    ) -> io::Result<Option<rs09_protocol::registry::Response>> {
        use rs09_protocol::registry::{Request, Response};
        let Some(auth) = self.config.authenticator.clone() else {
            return Ok(Some(match request {
                Request::Details { .. } => Response::Success,
                _ => Response::ContactError,
            }));
        };
        if let Request::Details { .. } = request {
            return Ok(Some(Response::Success));
        }
        self.metrics.auth_waiters.fetch_add(1, Ordering::Relaxed);
        let waiting = AuthWaiting(Arc::clone(&self.metrics));
        let permit = Arc::clone(&self.authentication)
            .acquire_owned()
            .await
            .map_err(io::Error::other)?;
        drop(waiting);
        let clock = Arc::clone(&self.config.auth_clock);
        let key = self.config.login_key.clone();
        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            crate::auth::registry::handle(&auth, request, &key, &*clock)
        })
        .await
        .map_err(io::Error::other)
    }
    async fn world_loop(
        &self,
        mut reader: Reader,
        initial: Vec<u8>,
        replies: mpsc::Sender<Envelope>,
        joined: crate::world::session::Joined,
    ) -> io::Result<()> {
        let crate::world::session::Joined {
            incoming,
            mut outgoing,
            ..
        } = joined;
        // Poll both directions independently: a full world's inbound queue must
        // not prevent draining its bounded outbound queue (and vice versa).
        let ingress = async {
            let mut decoder = rs09_protocol::game::Decoder::new(
                rs09_protocol::game::Direction::ClientToServer,
                self.config.max_ingress,
                32767,
            );
            decoder.push(&initial).map_err(io::Error::other)?;
            loop {
                while let Some(frame) = decoder.next_frame().map_err(io::Error::other)? {
                    timeout(self.config.read_timeout, incoming.send(frame))
                        .await
                        .map_err(|_| io::Error::other("world ingress timed out"))?
                        .map_err(|_| io::Error::other("world input closed"))?;
                }
                match timeout(self.config.read_timeout, reader.read())
                    .await
                    .map_err(|_| io::Error::other("world read timed out"))??
                {
                    Chunk::Binary(bytes) => decoder.push(&bytes).map_err(io::Error::other)?,
                    Chunk::Closed => return Ok(()),
                    Chunk::Text => return Err(io::Error::other("binary world frames required")),
                }
            }
        };
        let egress = async {
            while let Some(frames) = outgoing.recv().await {
                let mut wire = vec![];
                for frame in frames {
                    frame
                        .write(
                            rs09_protocol::game::Direction::ServerToClient,
                            None,
                            &mut wire,
                        )
                        .map_err(io::Error::other)?;
                }
                self.enqueue(&replies, wire.into(), None).await?;
            }
            self.enqueue(
                &replies,
                Bytes::new(),
                Some((1000, "World session ended".into())),
            )
            .await?;
            std::future::pending::<io::Result<()>>().await
        };
        tokio::select! {r=ingress=>r,r=egress=>r}
    }
    async fn compute_loop(
        &self,
        mut requests: mpsc::Receiver<rs09_protocol::js5::Request>,
        replies: mpsc::Sender<Envelope>,
        key: Arc<AtomicU8>,
    ) -> io::Result<()> {
        while let Some(request) = requests.recv().await {
            if let Some(bytes) = self
                .catalog
                .cached_reply(request, key.load(Ordering::Relaxed))
            {
                self.enqueue(&replies, bytes, None).await?;
                continue;
            }
            let permit = Arc::clone(&self.compute)
                .acquire_owned()
                .await
                .map_err(io::Error::other)?;
            let catalog = Arc::clone(&self.catalog);
            let key = Arc::clone(&key);
            let result = tokio::task::spawn_blocking(move || {
                let _permit = permit;
                catalog.reply(request, key.load(Ordering::Relaxed))
            })
            .await
            .map_err(io::Error::other)?
            .map_err(io::Error::other)?;
            if let Some(bytes) = result {
                self.enqueue(&replies, bytes, None).await?;
            }
        }
        Ok(())
    }
    async fn write_loop(
        &self,
        mut writer: Writer,
        mut replies: mpsc::Receiver<Envelope>,
    ) -> io::Result<()> {
        while let Some(envelope) = replies.recv().await {
            if !envelope.bytes.is_empty() {
                timeout(
                    self.config.write_timeout,
                    writer.write(envelope.bytes.clone()),
                )
                .await
                .map_err(|_| io::Error::other("client write timed out"))??;
                self.metrics.replies.fetch_add(1, Ordering::Relaxed);
                self.metrics
                    .sent_bytes
                    .fetch_add(envelope.bytes.len() as u64, Ordering::Relaxed);
            }
            if let Some((code, reason)) = &envelope.close {
                let _ = timeout(self.config.write_timeout, writer.close(*code, reason)).await;
                return Ok(());
            }
        }
        Ok(())
    }
}
struct AuthWaiting(Arc<Metrics>);
impl Drop for AuthWaiting {
    fn drop(&mut self) {
        self.0.auth_waiters.fetch_sub(1, Ordering::Relaxed);
    }
}
struct Active {
    metrics: Arc<Metrics>,
    _slot: OwnedSemaphorePermit,
    _address: AddressSlot,
}
/// One connection counted against its address's
/// [`Config::max_connections_per_ip`]; dropping it frees the place.
struct AddressSlot(Option<(Arc<AddressCounts>, IpAddr)>);
/// One address's wrong-password logins since `since`.
struct FailedLogins {
    since: Instant,
    count: u32,
}
/// The most addresses whose wrong-password logins are counted at once.
const FAILED_LOGIN_ADDRESSES: usize = 4096;
/// Wrong-password logins by address, bounded to [`FAILED_LOGIN_ADDRESSES`].
#[derive(Default)]
struct FailedLoginTable {
    entries: HashMap<IpAddr, FailedLogins>,
    /// When expired windows were last dropped.
    pruned: Option<Instant>,
}
impl FailedLoginTable {
    /// Counts one failure. When the table is full, expired windows are
    /// dropped at most once per sixteenth of a window, so a flood of new
    /// addresses costs one scan per interval instead of one per failure;
    /// an address that still finds no room is not counted until one frees.
    fn fail(&mut self, address: IpAddr, now: Instant, window: Duration) {
        if !self.entries.contains_key(&address) && self.entries.len() >= FAILED_LOGIN_ADDRESSES {
            let due = self
                .pruned
                .is_none_or(|last| now.duration_since(last) >= window / 16);
            if due {
                self.entries
                    .retain(|_, entry| now.duration_since(entry.since) < window);
                self.pruned = Some(now);
            }
            if self.entries.len() >= FAILED_LOGIN_ADDRESSES {
                return;
            }
        }
        let entry = self.entries.entry(address).or_insert(FailedLogins {
            since: now,
            count: 0,
        });
        if now.duration_since(entry.since) >= window {
            *entry = FailedLogins {
                since: now,
                count: 0,
            };
        }
        entry.count += 1;
    }
}
/// The open connections of each counted address.
type AddressCounts = Mutex<HashMap<IpAddr, usize>>;
impl Drop for AddressSlot {
    fn drop(&mut self) {
        if let Some((counts, address)) = self.0.take() {
            let mut counts = counts.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(count) = counts.get_mut(&address) {
                *count -= 1;
                if *count == 0 {
                    counts.remove(&address);
                }
            }
        }
    }
}
impl Drop for Active {
    fn drop(&mut self) {
        self.metrics.active.fetch_sub(1, Ordering::Relaxed);
    }
}
struct Budget {
    metrics: Arc<Metrics>,
    weight: usize,
    _permit: OwnedSemaphorePermit,
}
impl Drop for Budget {
    fn drop(&mut self) {
        self.metrics
            .queued_bytes
            .fetch_sub(self.weight, Ordering::Relaxed);
    }
}
struct Envelope {
    bytes: Bytes,
    close: Option<(u16, String)>,
    _budget: Budget,
}

#[cfg(test)]
mod address_limit_tests {
    use super::*;
    use rs09_cache::{
        Limits,
        store::{StorageMode, Store},
    };

    fn service(max_connections_per_ip: usize) -> Arc<Service> {
        let directory =
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/cache");
        let limits = Limits::default();
        let store = Store::open(&directory, StorageMode::Resident, limits).unwrap();
        let catalog = Arc::new(Catalog::new(store, limits, 128, 1_000_000).unwrap());
        let config = Config {
            max_connections_per_ip,
            ..Config::default()
        };
        Service::new(catalog, config, 530).unwrap()
    }

    #[test]
    fn an_address_holds_at_most_its_limit_and_a_closed_connection_frees_its_place() {
        let service = service(2);
        let remote: IpAddr = "203.0.113.7".parse().unwrap();
        let other: IpAddr = "203.0.113.8".parse().unwrap();
        let first = service.admit_address(remote).unwrap();
        let _second = service.admit_address(remote).unwrap();
        assert!(service.admit_address(remote).is_none());
        // The same address seen as IPv4-mapped IPv6 is the same address.
        assert!(
            service
                .admit_address("::ffff:203.0.113.7".parse().unwrap())
                .is_none()
        );
        assert!(service.admit_address(other).is_some());
        drop(first);
        assert!(service.admit_address(remote).is_some());
    }

    #[test]
    fn wrong_passwords_block_an_address_until_its_window_ends() {
        let service = service(32);
        let remote: IpAddr = "203.0.113.9".parse().unwrap();
        let other: IpAddr = "203.0.113.10".parse().unwrap();
        let start = Instant::now();
        let window = service.config.failed_login_window;
        for _ in 0..9 {
            service.login_failed(remote, start);
        }
        assert!(!service.login_blocked(remote, start));
        service.login_failed("::ffff:203.0.113.9".parse().unwrap(), start);
        assert!(service.login_blocked(remote, start + window / 2));
        assert!(!service.login_blocked(other, start));
        // The window ends: the address may try again, from a fresh count.
        assert!(!service.login_blocked(remote, start + window));
        service.login_failed(remote, start + window);
        assert!(!service.login_blocked(remote, start + window));
        // Loopback is never counted.
        let local: IpAddr = "127.0.0.1".parse().unwrap();
        for _ in 0..20 {
            service.login_failed(local, start);
        }
        assert!(!service.login_blocked(local, start));
    }

    #[test]
    fn failure_tracking_is_bounded_and_prunes_once_per_interval() {
        let window = Duration::from_secs(300);
        let start = Instant::now();
        let mut table = FailedLoginTable::default();
        let address = |n: usize| IpAddr::from([10, (n >> 16) as u8, (n >> 8) as u8, n as u8]);
        for n in 0..FAILED_LOGIN_ADDRESSES {
            table.fail(address(n), start, window);
        }
        // Full of live windows: a new address is not counted, the table stays bounded.
        table.fail(address(FAILED_LOGIN_ADDRESSES), start, window);
        assert_eq!(table.entries.len(), FAILED_LOGIN_ADDRESSES);
        assert!(!table.entries.contains_key(&address(FAILED_LOGIN_ADDRESSES)));
        assert_eq!(table.pruned, Some(start));
        // Known addresses keep counting.
        table.fail(address(0), start, window);
        assert_eq!(table.entries[&address(0)].count, 2);
        // After the windows end, the next prune (not before its interval) frees room.
        let later = start + window;
        table.fail(address(FAILED_LOGIN_ADDRESSES), later, window);
        assert_eq!(table.pruned, Some(later));
        assert_eq!(table.entries.len(), 1);
        // Within the interval no further scan runs.
        table.fail(
            address(FAILED_LOGIN_ADDRESSES + 1),
            later + window / 32,
            window,
        );
        assert_eq!(table.pruned, Some(later));
    }

    #[test]
    fn loopback_and_a_zero_limit_are_not_counted() {
        let service = service(1);
        let held: Vec<_> = (0..4)
            .map(|_| service.admit_address("127.0.0.1".parse().unwrap()).unwrap())
            .collect();
        assert_eq!(held.len(), 4);
        assert!(service.per_ip.lock().unwrap().is_empty());
        let unlimited = super::address_limit_tests::service(0);
        let remote: IpAddr = "198.51.100.1".parse().unwrap();
        let _a = unlimited.admit_address(remote).unwrap();
        assert!(unlimited.admit_address(remote).is_some());
    }
}
