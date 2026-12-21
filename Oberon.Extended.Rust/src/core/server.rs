//! WebSocket server compatible with the Oberon Remote Input app on Xbox.
//!
//! One Xbox is active at a time (the upstream use case); pairing probes can coexist.
//! Every `0xFA` request is answered with the latest 100-byte packet published by the
//! input engine, and the 16 rumble bytes of 17-byte requests drive the local pad.
#![allow(dead_code)]

use std::io::ErrorKind;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use parking_lot::{Mutex, RwLock};
use tungstenite::protocol::WebSocketConfig;
use tungstenite::Message;

use super::protocol::{neutral_packet, DEFAULT_PORT, MAGIC_HANDSHAKE, MAGIC_REQUEST, PACKET_SIZE};
use super::{Event, EventBus, LogLevel, LogSink};

#[derive(Clone, Debug)]
pub struct ClientInfo {
    pub id: u64,
    pub addr: String,
    pub since: Instant,
    pub requests: u64,
}

pub struct ServerState {
    packet: RwLock<Box<[u8; PACKET_SIZE]>>,
    rumble: Mutex<[u8; 16]>,
    silent_rumble: [u8; 16],
    paused: AtomicBool,
    last_request: Mutex<Option<Instant>>,
    requests: AtomicU64,
    responses: AtomicU64,
    pub clients: Mutex<Vec<ClientInfo>>,
    pub connected_at: Mutex<Option<Instant>>,
    next_id: AtomicU64,
}

impl ServerState {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            packet: RwLock::new(Box::new(neutral_packet())),
            rumble: Mutex::new([0; 16]),
            silent_rumble: [0; 16],
            paused: AtomicBool::new(false),
            last_request: Mutex::new(None),
            requests: AtomicU64::new(0),
            responses: AtomicU64::new(0),
            clients: Mutex::new(Vec::new()),
            connected_at: Mutex::new(None),
            next_id: AtomicU64::new(1),
        })
    }

    pub fn publish(&self, snapshot: [u8; PACKET_SIZE]) {
        **self.packet.write() = snapshot;
    }

    pub fn packet(&self) -> [u8; PACKET_SIZE] {
        **self.packet.read()
    }

    pub fn paused(&self) -> bool {
        self.paused.load(Ordering::Relaxed)
    }

    pub fn set_paused(&self, paused: bool) {
        self.paused.store(paused, Ordering::Relaxed);
        if paused {
            *self.rumble.lock() = [0; 16];
        }
    }

    /// Rumble for local pads: silenced when paused or when the Xbox stopped asking (> 1 s).
    pub fn rumble(&self) -> [u8; 16] {
        if self.paused()
            || self
                .request_age()
                .is_none_or(|a| a > Duration::from_secs(1))
        {
            self.silent_rumble
        } else {
            *self.rumble.lock()
        }
    }

    pub fn request_age(&self) -> Option<Duration> {
        self.last_request.lock().map(|t| t.elapsed())
    }

    pub fn requests(&self) -> u64 {
        self.requests.load(Ordering::Relaxed)
    }

    pub fn responses(&self) -> u64 {
        self.responses.load(Ordering::Relaxed)
    }

    fn on_request(&self, rumble: Option<[u8; 16]>) {
        *self.last_request.lock() = Some(Instant::now());
        self.requests.fetch_add(1, Ordering::Relaxed);
        if let Some(r) = rumble {
            if !self.paused() {
                *self.rumble.lock() = r;
            }
        }
    }

    fn remove_client(&self, id: u64) {
        let mut clients = self.clients.lock();
        if let Some(pos) = clients.iter().position(|c| c.id == id) {
            clients.remove(pos);
        }
        if clients.is_empty() {
            *self.rumble.lock() = [0; 16];
            *self.connected_at.lock() = None;
        }
    }

    /// The Xbox currently driving rumble, if any client asked recently.
    pub fn active_client(&self) -> Option<ClientInfo> {
        let fresh = self
            .request_age()
            .is_some_and(|a| a <= Duration::from_secs(2));
        if !fresh {
            return None;
        }
        self.clients
            .lock()
            .iter()
            .max_by_key(|c| c.requests)
            .cloned()
    }
}

pub struct Server {
    pub state: Arc<ServerState>,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
    pub port: u16,
    pub bind_ip: Ipv4Addr,
}

impl Server {
    pub fn start(
        state: Arc<ServerState>,
        bus: Arc<EventBus>,
        log: LogSink,
        bind_ip: Ipv4Addr,
        port: u16,
    ) -> std::io::Result<Server> {
        if port == 0 {
            return Err(std::io::Error::new(ErrorKind::InvalidInput, "port"));
        }
        let listener = TcpListener::bind(SocketAddr::new(IpAddr::V4(bind_ip), port))?;
        listener.set_nonblocking(true)?;
        let stop = Arc::new(AtomicBool::new(false));
        let stop_thread = stop.clone();
        let machine = machine_name();
        let log_thread = log.clone();
        let state_thread = state.clone();
        let handle = thread::Builder::new()
            .name("oberon-websocket".into())
            .spawn(move || {
                accept_loop(
                    listener,
                    state_thread,
                    bus,
                    log_thread,
                    stop_thread,
                    machine,
                )
            })?;
        log.push(
            LogLevel::Info,
            format!("Servidor ouvindo em ws://{bind_ip}:{port}"),
        );
        Ok(Server {
            state,
            stop,
            handle: Some(handle),
            port,
            bind_ip,
        })
    }

    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop();
    }
}

fn machine_name() -> String {
    gethostname::gethostname()
        .to_string_lossy()
        .trim()
        .to_string()
}

fn accept_loop(
    listener: TcpListener,
    state: Arc<ServerState>,
    bus: Arc<EventBus>,
    log: LogSink,
    stop: Arc<AtomicBool>,
    machine: String,
) {
    let handshake = {
        let mut v = vec![MAGIC_HANDSHAKE];
        v.extend_from_slice(machine.as_bytes());
        v
    };
    let mut workers: Vec<JoinHandle<()>> = Vec::new();
    while !stop.load(Ordering::SeqCst) {
        match listener.accept() {
            Ok((stream, addr)) => {
                let state = state.clone();
                let bus = bus.clone();
                let log = log.clone();
                let handshake = handshake.clone();
                let stop_client = stop.clone();
                workers.push(thread::spawn(move || {
                    handle_client(stream, addr, state, bus, log, handshake, stop_client)
                }));
            }
            Err(e) if e.kind() == ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(20));
            }
            Err(e) => {
                log.push(LogLevel::Error, format!("Rede: {e}"));
                thread::sleep(Duration::from_millis(100));
            }
        }
        workers.retain(|w| !w.is_finished());
    }
    for w in workers {
        let _ = w.join();
    }
    log.push(LogLevel::Info, "Servidor parado.".to_string());
}

fn handle_client(
    stream: TcpStream,
    addr: SocketAddr,
    state: Arc<ServerState>,
    bus: Arc<EventBus>,
    log: LogSink,
    handshake: Vec<u8>,
    stop: Arc<AtomicBool>,
) {
    let _ = stream.set_nodelay(true);
    let _ = stream.set_read_timeout(Some(Duration::from_millis(400)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
    let config = WebSocketConfig::default()
        .max_message_size(Some(4096))
        .max_frame_size(Some(4096));
    let mut ws = match tungstenite::accept_with_config(stream, Some(config)) {
        Ok(ws) => ws,
        Err(e) => {
            log.push(LogLevel::Warn, format!("Handshake recusado ({addr}): {e}"));
            return;
        }
    };
    let id = state.next_id.fetch_add(1, Ordering::Relaxed);
    let ip = addr.ip().to_string();
    state.clients.lock().push(ClientInfo {
        id,
        addr: ip.clone(),
        since: Instant::now(),
        requests: 0,
    });
    *state.connected_at.lock() = Some(Instant::now());
    log.push(LogLevel::Info, format!("Conexão recebida: {ip}"));
    bus.send(Event::ClientConnected { addr: ip.clone() });
    if let Err(e) = ws.send(Message::binary(handshake.clone())) {
        log.push(LogLevel::Warn, format!("Falha ao enviar handshake: {e}"));
    }

    loop {
        if stop.load(Ordering::SeqCst) {
            break; // server shutdown: release the connection so stop() can join.
        }
        match ws.read() {
            Ok(msg) => match msg {
                Message::Binary(data) => {
                    let bytes: &[u8] = &data;
                    let rumble = match bytes {
                        [MAGIC_REQUEST] => Some(None),
                        [MAGIC_REQUEST, r @ ..] if r.len() == 16 => {
                            let mut arr = [0u8; 16];
                            arr.copy_from_slice(r);
                            Some(Some(arr))
                        }
                        _ => None,
                    };
                    if let Some(rumble) = rumble {
                        state.on_request(rumble);
                        if let Some(c) = state.clients.lock().iter_mut().find(|c| c.id == id) {
                            c.requests += 1;
                        }
                        let reply = if state.paused() {
                            neutral_packet()
                        } else {
                            state.packet()
                        };
                        if ws.send(Message::binary(reply.to_vec())).is_err() {
                            break;
                        }
                        state.responses.fetch_add(1, Ordering::Relaxed);
                    }
                }
                Message::Close(_) => {
                    let _ = ws.close(None);
                    break;
                }
                _ => {}
            },
            Err(tungstenite::Error::Io(e))
                if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) =>
            {
                // Idle tick: keep the connection open, just wait for the next request.
                continue;
            }
            Err(_) => break,
        }
    }
    state.remove_client(id);
    bus.send(Event::ClientDisconnected { addr: ip.clone() });
    log.push(LogLevel::Info, format!("Conexão encerrada: {ip}"));
}

/// Validates that `address` is assigned to this computer (or loopback / any).
pub fn is_local_bind_address(address: Ipv4Addr) -> bool {
    if address.is_loopback() || address.is_unspecified() {
        return true;
    }
    if_addrs::get_if_addrs()
        .map(|ifs| {
            ifs.iter()
                .any(|i| !i.is_loopback() && i.ip() == IpAddr::V4(address))
        })
        .unwrap_or(false)
}

pub fn default_port() -> u16 {
    DEFAULT_PORT
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bind_address_validation() {
        assert!(is_local_bind_address(Ipv4Addr::LOCALHOST));
        assert!(!is_local_bind_address(Ipv4Addr::new(203, 0, 113, 123)));
    }
}
