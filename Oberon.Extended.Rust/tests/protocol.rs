//! End-to-end tests for the WebSocket protocol spoken with the Oberon Remote
//! Input app on the Xbox. The real server thread runs on 127.0.0.1 with an
//! ephemeral port and a tungstenite client plays the role of the Xbox.

use std::net::{Ipv4Addr, TcpListener};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use oberon_extended::core::protocol::{
    neutral_packet, MAGIC_HANDSHAKE, MAGIC_INPUT, MAGIC_REQUEST, PACKET_SIZE,
};
use oberon_extended::core::server::{Server, ServerState};
use oberon_extended::core::{EventBus, LogBus, TestPattern};
use tungstenite::Message;

static NETWORK_TEST_LOCK: Mutex<()> = Mutex::new(());

fn free_port() -> u16 {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral");
    l.local_addr().unwrap().port()
}

struct Harness {
    server: Server,
    state: std::sync::Arc<ServerState>,
    _serial: MutexGuard<'static, ()>,
}

impl Harness {
    fn start() -> (Self, tungstenite::WebSocket<std::net::TcpStream>) {
        // Each test selects then releases an ephemeral port before Server binds it.
        // Keep network tests serialized to prevent Windows runner port races.
        let serial = NETWORK_TEST_LOCK
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let state = ServerState::new();
        let port = free_port();
        let server = Server::start(
            state.clone(),
            std::sync::Arc::new(EventBus::default()),
            oberon_extended::core::LogSink(std::sync::Arc::new(LogBus::default())),
            Ipv4Addr::LOCALHOST,
            port,
        )
        .expect("server start");
        let ws = connect(port);
        (
            Self {
                server,
                state,
                _serial: serial,
            },
            ws,
        )
    }
}

fn connect(port: u16) -> tungstenite::WebSocket<std::net::TcpStream> {
    let stream = std::net::TcpStream::connect(("127.0.0.1", port)).expect("connect");
    stream
        .set_read_timeout(Some(Duration::from_millis(400)))
        .unwrap();
    tungstenite::client(format!("ws://127.0.0.1:{port}/"), stream)
        .expect("websocket handshake")
        .0
}

fn recv_binary(ws: &mut tungstenite::WebSocket<std::net::TcpStream>) -> Option<Vec<u8>> {
    match ws.read() {
        Ok(Message::Binary(b)) => Some(b.to_vec()),
        _ => None,
    }
}

/// Reads and ignores non-request messages; returns None on timeout.
fn recv_quiet(ws: &mut tungstenite::WebSocket<std::net::TcpStream>) -> Option<Vec<u8>> {
    match ws.read() {
        Ok(Message::Binary(b)) => Some(b.to_vec()),
        Err(tungstenite::Error::Io(e))
            if matches!(
                e.kind(),
                std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
            ) =>
        {
            None
        }
        _ => None,
    }
}

#[test]
fn handshake_starts_with_magic_and_hostname() {
    let (_h, mut ws) = Harness::start();
    let hello = recv_binary(&mut ws).expect("handshake frame");
    assert!(hello.len() > 1, "handshake must contain the hostname");
    assert_eq!(hello[0], MAGIC_HANDSHAKE, "first byte is 0x0A");
    let name = String::from_utf8_lossy(&hello[1..]).to_string();
    assert!(!name.is_empty() && !name.contains('\0'));
}

#[test]
fn request_returns_latest_packet_and_rumble_reaches_state() {
    let (h, mut ws) = Harness::start();
    let _ = recv_binary(&mut ws).unwrap();

    // Neutral packet first.
    ws.send(Message::binary(vec![MAGIC_REQUEST])).unwrap();
    let reply = recv_binary(&mut ws).expect("reply to 0xFA");
    assert_eq!(reply.len(), PACKET_SIZE);
    assert_eq!(reply, neutral_packet().to_vec());

    // Publish a custom snapshot: the very next request must get it verbatim.
    let mut snap = [0u8; PACKET_SIZE];
    snap[0] = MAGIC_INPUT;
    snap[4] = 0x34;
    snap[5] = 0x12; // slot 0, LX = 0x1234
    snap[99] = 0xAB;
    h.state.publish(snap);
    ws.send(Message::binary(vec![MAGIC_REQUEST])).unwrap();
    assert_eq!(recv_binary(&mut ws).unwrap(), snap.to_vec());

    // 17-byte request carries 16 rumble bytes: [left, right, leftTrig, rightTrig, ...]
    let mut req = vec![MAGIC_REQUEST];
    let rumble: [u8; 16] = [200, 120, 0, 0, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9];
    req.extend_from_slice(&rumble);
    ws.send(Message::binary(req)).unwrap();
    assert!(recv_binary(&mut ws).is_some());
    let got = h.state.rumble();
    assert_eq!(&got[..4], &[200, 120, 0, 0]);
    assert_eq!(h.state.requests(), 3);
    let deadline = Instant::now() + Duration::from_millis(250);
    while h.state.responses() < 3 && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(h.state.responses(), 3);
}

#[test]
fn malformed_requests_are_ignored() {
    let (h, mut ws) = Harness::start();
    let _ = recv_binary(&mut ws).unwrap();
    for bad in [
        vec![MAGIC_REQUEST, 1],
        vec![MAGIC_REQUEST; 18],
        vec![MAGIC_REQUEST; 15],
        vec![0x00; 100],
        vec![],
    ] {
        ws.send(Message::binary(bad)).unwrap();
    }
    assert!(
        recv_quiet(&mut ws).is_none(),
        "no reply expected for garbage"
    );
    assert_eq!(h.state.requests(), 0);
    // The connection stays usable.
    ws.send(Message::binary(vec![MAGIC_REQUEST])).unwrap();
    assert!(recv_binary(&mut ws).is_some());
}

#[test]
fn paused_server_sends_neutral_packet_and_silences_rumble() {
    let (h, mut ws) = Harness::start();
    let _ = recv_binary(&mut ws).unwrap();
    let mut snap = [0u8; PACKET_SIZE];
    snap[0] = MAGIC_INPUT;
    snap[3] = 77;
    h.state.publish(snap);
    h.state.set_paused(true);
    let mut req = vec![MAGIC_REQUEST];
    req.extend_from_slice(&[250u8; 16]);
    ws.send(Message::binary(req)).unwrap();
    assert_eq!(recv_binary(&mut ws).unwrap(), neutral_packet().to_vec());
    assert_eq!(h.state.rumble(), [0u8; 16], "paused => no vibration");
    h.state.set_paused(false);
}

#[test]
fn rumble_expires_one_second_after_last_request() {
    let (h, mut ws) = Harness::start();
    let _ = recv_binary(&mut ws).unwrap();
    let mut req = vec![MAGIC_REQUEST];
    req.extend_from_slice(&[255u8; 16]);
    ws.send(Message::binary(req)).unwrap();
    assert!(recv_binary(&mut ws).is_some());
    assert_eq!(h.state.rumble()[0], 255);
    // The Xbox stopped asking (paused game / dashboard): let the lease expire.
    std::thread::sleep(Duration::from_millis(1100));
    assert_eq!(h.state.rumble(), [0u8; 16]);
    // Asking again re-arms it immediately.
    let mut req = vec![MAGIC_REQUEST];
    req.extend_from_slice(&[99u8; 16]);
    ws.send(Message::binary(req)).unwrap();
    assert!(recv_binary(&mut ws).is_some());
    assert_eq!(h.state.rumble()[0], 99);
}

#[test]
fn server_stops_and_port_is_freed() {
    let (mut h, mut ws) = Harness::start();
    let _ = recv_binary(&mut ws).unwrap();
    let port = h.server.port;
    let started = Instant::now();
    h.server.stop();
    drop(ws);
    assert!(
        started.elapsed() < Duration::from_secs(3),
        "stop() must return promptly"
    );
    // Port can be bound again right away.
    let l = TcpListener::bind(("127.0.0.1", port));
    assert!(l.is_ok(), "listener must be released: {l:?}");
    drop(l);
    let _ = h.state.requests();
}

#[test]
fn two_clients_are_tracked() {
    let (h, mut a) = Harness::start();
    let _ = recv_binary(&mut a).unwrap();
    let mut b = connect(h.server.port);
    let _ = recv_binary(&mut b).unwrap();
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(h.state.clients.lock().len(), 2);
}

#[test]
fn test_patterns_have_expected_shape() {
    // Short: 0.6 s at 70 %.
    assert!((TestPattern::Short.strength(Duration::from_millis(10)) - 0.7).abs() < 1e-6);
    assert_eq!(TestPattern::Short.strength(Duration::from_millis(600)), 0.0);
    // Long: 1.6 s at full strength.
    assert_eq!(TestPattern::Long.strength(Duration::from_millis(1500)), 1.0);
    assert_eq!(TestPattern::Long.strength(Duration::from_millis(1600)), 0.0);
    // Pulse: 3 bursts of 0.25 s inside a 666 ms cycle.
    assert_eq!(TestPattern::Pulse.strength(Duration::from_millis(0)), 1.0);
    assert_eq!(TestPattern::Pulse.strength(Duration::from_millis(300)), 0.0);
    assert_eq!(TestPattern::Pulse.strength(Duration::from_millis(666)), 1.0);
    assert_eq!(
        TestPattern::Pulse.strength(Duration::from_millis(1999)),
        1.0
    );
    assert_eq!(
        TestPattern::Pulse.strength(Duration::from_millis(2000)),
        0.0
    );
    assert!(TestPattern::ALL.contains(&TestPattern::Long));
}
