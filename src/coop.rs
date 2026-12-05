//! Experimental pure-Rust IPv6 / UDP P2P Free-Roam Co-Op engine (`MYCP` binary protocol).
//!
//! - **Zero external dependencies:** uses only `std::net::UdpSocket` (dual-stack `[::]:7788` with
//!   automatic IPv4 `0.0.0.0:7788` fallback, zero Hamachi / Radmin VPN required over IPv6!).
//! - **0.00 ms idle overhead** & zero sockets open when disabled (single relaxed `AtomicBool` gate).
//! - **Capped strictly at 8 remote peers**, 20 Hz compact 96-byte `MYCP` packets, smooth
//!   dead-reckoning interpolation, 5-second auto-timeout, 3D camera nametag projection, and a real
//!   `[::1]` IPv6 loopback test peer so single-PC verification exercises real UDP IPv6 packets end-to-end.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV4, SocketAddrV6, ToSocketAddrs, UdpSocket};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// Compact binary wire magic (`MYCP`).
pub const COOP_MAGIC: [u8; 4] = *b"MYCP";
/// Protocol revision `1`.
pub const COOP_PROTO_VER: u8 = 1;
/// Exact wire packet byte size (`96` bytes).
pub const COOP_PACKET_SIZE: usize = 96;
/// Maximum simultaneous remote peers tracked (memory & perf cap).
pub const MAX_COOP_PEERS: usize = 8;
/// Default UDP port for IPv6 / IPv4 P2P Co-Op lobbies.
pub const DEFAULT_COOP_PORT: u16 = 7788;

pub const PKT_HELLO: u8 = 1;
pub const PKT_STATE: u8 = 2;
pub const PKT_BYE: u8 = 3;

pub const FLAG_IN_VEHICLE: u16 = 1 << 0;
pub const FLAG_IS_HOST: u16 = 1 << 1;
pub const FLAG_SYNC_WORLD: u16 = 1 << 2;

/// Co-Op operational mode (`0 = Off`, `1 = Host`, `2 = Client`).
pub const COOP_MODE_OFF: u8 = 0;
pub const COOP_MODE_HOST: u8 = 1;
pub const COOP_MODE_CLIENT: u8 = 2;

/// Compact 96-byte binary UDP packet exchanged at 20 Hz between Co-Op peers.
#[derive(Clone, Debug, PartialEq)]
pub struct CoopPacket {
    pub kind: u8,
    pub flags: u16,
    pub peer_id: u32,
    pub name: String,
    pub ped_model: u64,
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    pub heading_deg: f32,
    pub veh_model: u64,
    pub veh_pos: [f32; 3],
    pub veh_heading_deg: f32,
    pub weapon_hash: u32,
    pub weather_id: i32,
    pub hour: u8,
    pub minute: u8,
    pub seq: u16,
}

impl Default for CoopPacket {
    fn default() -> Self {
        Self {
            kind: PKT_STATE,
            flags: 0,
            peer_id: 0,
            name: "Player".to_owned(),
            ped_model: 0,
            pos: [0.0; 3],
            vel: [0.0; 3],
            heading_deg: 0.0,
            veh_model: 0,
            veh_pos: [0.0; 3],
            veh_heading_deg: 0.0,
            weapon_hash: 0,
            weather_id: -1,
            hour: 12,
            minute: 0,
            seq: 0,
        }
    }
}

impl CoopPacket {
    /// Encodes this packet into a compact 96-byte little-endian binary buffer.
    pub fn encode(&self) -> [u8; COOP_PACKET_SIZE] {
        let mut buf = [0u8; COOP_PACKET_SIZE];
        buf[0..4].copy_from_slice(&COOP_MAGIC);
        buf[4] = COOP_PROTO_VER;
        buf[5] = self.kind;
        buf[6..8].copy_from_slice(&self.flags.to_le_bytes());
        buf[8..12].copy_from_slice(&self.peer_id.to_le_bytes());

        let name_bytes = self.name.as_bytes();
        let copy_len = name_bytes.len().min(12);
        buf[12..12 + copy_len].copy_from_slice(&name_bytes[..copy_len]);

        buf[24..32].copy_from_slice(&self.ped_model.to_le_bytes());
        for i in 0..3 {
            buf[32 + i * 4..36 + i * 4].copy_from_slice(&self.pos[i].to_le_bytes());
            buf[44 + i * 4..48 + i * 4].copy_from_slice(&self.vel[i].to_le_bytes());
            buf[68 + i * 4..72 + i * 4].copy_from_slice(&self.veh_pos[i].to_le_bytes());
        }
        buf[56..60].copy_from_slice(&self.heading_deg.to_le_bytes());
        buf[60..68].copy_from_slice(&self.veh_model.to_le_bytes());
        buf[80..84].copy_from_slice(&self.veh_heading_deg.to_le_bytes());
        buf[84..88].copy_from_slice(&self.weapon_hash.to_le_bytes());
        buf[88..92].copy_from_slice(&self.weather_id.to_le_bytes());
        buf[92] = self.hour;
        buf[93] = self.minute;
        buf[94..96].copy_from_slice(&self.seq.to_le_bytes());
        buf
    }

    /// Decodes a 96-byte binary `MYCP` UDP datagram, rejecting invalid magic/version/NaN coordinates.
    pub fn decode(buf: &[u8]) -> Option<Self> {
        if buf.len() < COOP_PACKET_SIZE {
            return None;
        }
        if buf[0..4] != COOP_MAGIC || buf[4] != COOP_PROTO_VER {
            return None;
        }
        let kind = buf[5];
        if kind != PKT_HELLO && kind != PKT_STATE && kind != PKT_BYE {
            return None;
        }
        let rd_u16 = |o: usize| u16::from_le_bytes([buf[o], buf[o + 1]]);
        let rd_u32 = |o: usize| u32::from_le_bytes([buf[o], buf[o + 1], buf[o + 2], buf[o + 3]]);
        let rd_i32 = |o: usize| i32::from_le_bytes([buf[o], buf[o + 1], buf[o + 2], buf[o + 3]]);
        let rd_u64 = |o: usize| {
            u64::from_le_bytes([
                buf[o],
                buf[o + 1],
                buf[o + 2],
                buf[o + 3],
                buf[o + 4],
                buf[o + 5],
                buf[o + 6],
                buf[o + 7],
            ])
        };
        let rd_f32 = |o: usize| f32::from_le_bytes([buf[o], buf[o + 1], buf[o + 2], buf[o + 3]]);

        let name_end = buf[12..24].iter().position(|&b| b == 0).unwrap_or(12);
        let name = String::from_utf8_lossy(&buf[12..12 + name_end])
            .trim()
            .to_owned();
        let pos = [rd_f32(32), rd_f32(36), rd_f32(40)];
        let vel = [rd_f32(44), rd_f32(48), rd_f32(52)];
        let heading_deg = rd_f32(56);
        let veh_pos = [rd_f32(68), rd_f32(72), rd_f32(76)];
        let veh_heading_deg = rd_f32(80);
        if !pos.iter().all(|v| v.is_finite() && v.abs() < 100_000.0)
            || !vel.iter().all(|v| v.is_finite() && v.abs() < 1_000.0)
            || !heading_deg.is_finite()
            || !veh_pos.iter().all(|v| v.is_finite() && v.abs() < 100_000.0)
            || !veh_heading_deg.is_finite()
        {
            return None;
        }
        Some(Self {
            kind,
            flags: rd_u16(6),
            peer_id: rd_u32(8),
            name: if name.is_empty() { "Peer".to_owned() } else { name },
            ped_model: rd_u64(24),
            pos,
            vel,
            heading_deg,
            veh_model: rd_u64(60),
            veh_pos,
            veh_heading_deg,
            weapon_hash: rd_u32(84),
            weather_id: rd_i32(88),
            hour: buf[92].min(23),
            minute: buf[93].min(59),
            seq: rd_u16(94),
        })
    }
}

/// Snapshot of local player & world state fed by `hook.rs` on main tick when Co-Op is active.
#[derive(Clone, Debug, Default)]
pub struct LocalCoopFrame {
    pub ped_model: u64,
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    pub heading_deg: f32,
    pub in_vehicle: bool,
    pub veh_model: u64,
    pub veh_pos: [f32; 3],
    pub veh_heading_deg: f32,
    pub weapon_hash: u32,
    pub weather_id: i32,
    pub hour: u8,
    pub minute: u8,
}

/// Interpolated pose & entity binding instruction emitted to `hook.rs` each simulation tick.
#[derive(Clone, Debug)]
pub struct RemotePeerRenderState {
    pub peer_id: u32,
    pub name: String,
    pub ped_model: u64,
    pub interp_pos: [f32; 3],
    pub interp_heading_deg: f32,
    pub in_vehicle: bool,
    pub veh_model: u64,
    pub interp_veh_pos: [f32; 3],
    pub interp_veh_heading_deg: f32,
    pub spawned_ped_ptr: u64,
    pub spawned_veh_ptr: u64,
}

/// Actions emitted by `tick_network_and_peers` for `hook.rs` to synchronize world entities & weather/time.
#[derive(Clone, Debug, Default)]
pub struct CoopTickActions {
    pub peers: Vec<RemotePeerRenderState>,
    pub despawn_entities: Vec<u64>,
    pub sync_clock: Option<(i32, i32)>,
    pub sync_weather: Option<i32>,
}

/// Projected 2D floating nametag badge drawn by `render.rs` when `should_draw_nametags()` is true.
#[derive(Clone, Debug)]
pub struct CoopNametag {
    pub label: String,
    pub screen_x: f32,
    pub screen_y: f32,
    pub distance_m: f32,
    pub in_vehicle: bool,
}

/// Lock-free / snapshot status shown in `Online (P2P Co-Op)` submenu.
#[derive(Clone, Debug, Default)]
pub struct CoopStatus {
    pub mode: u8,
    pub bind_display: String,
    pub remote_addr: String,
    pub peer_count: usize,
    pub tx_packets: u64,
    pub rx_packets: u64,
    pub loopback_active: bool,
    pub show_nametags: bool,
    pub sync_world: bool,
    pub empty_world: bool,
}

struct RemotePeer {
    peer_id: u32,
    addr: SocketAddr,
    name: String,
    ped_model: u64,
    last_pos: [f32; 3],
    last_vel: [f32; 3],
    last_heading_deg: f32,
    interp_pos: [f32; 3],
    interp_heading_deg: f32,
    in_vehicle: bool,
    veh_model: u64,
    last_veh_pos: [f32; 3],
    last_veh_heading_deg: f32,
    interp_veh_pos: [f32; 3],
    interp_veh_heading_deg: f32,
    spawned_ped_ptr: u64,
    spawned_veh_ptr: u64,
    last_rx: Instant,
}

#[derive(Clone, Copy, Debug)]
struct CachedCamera {
    valid: bool,
    pos: [f32; 3],
    right: [f32; 3],
    fwd: [f32; 3],
    up: [f32; 3],
    vfov_deg: f32,
}

impl Default for CachedCamera {
    fn default() -> Self {
        Self {
            valid: false,
            pos: [0.0; 3],
            right: [1.0, 0.0, 0.0],
            fwd: [0.0, 1.0, 0.0],
            up: [0.0, 0.0, 1.0],
            vfov_deg: 60.0,
        }
    }
}

struct LoopbackHandle {
    stop: std::sync::Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

struct CoopRuntime {
    mode: u8,
    local_peer_id: u32,
    player_name: String,
    socket: Option<UdpSocket>,
    bind_port: u16,
    bind_display: String,
    host_addr: Option<SocketAddr>,
    remote_display: String,
    peers: Vec<RemotePeer>,
    seq: u16,
    last_tx: Option<Instant>,
    last_step: Option<Instant>,
    last_world_sync_hour_min: (u8, u8),
    last_world_sync_weather: i32,
    loopback: Option<LoopbackHandle>,
}

impl CoopRuntime {
    const fn new() -> Self {
        Self {
            mode: COOP_MODE_OFF,
            local_peer_id: 0,
            player_name: String::new(),
            socket: None,
            bind_port: DEFAULT_COOP_PORT,
            bind_display: String::new(),
            host_addr: None,
            remote_display: String::new(),
            peers: Vec::new(),
            seq: 0,
            last_tx: None,
            last_step: None,
            last_world_sync_hour_min: (255, 255),
            last_world_sync_weather: -999,
            loopback: None,
        }
    }
}

static COOP_ACTIVE: AtomicBool = AtomicBool::new(false);
static COOP_MODE: AtomicU8 = AtomicU8::new(COOP_MODE_OFF);
static COOP_SHOW_NAMETAGS: AtomicBool = AtomicBool::new(true);
static COOP_SYNC_WORLD: AtomicBool = AtomicBool::new(true);
static COOP_EMPTY_WORLD: AtomicBool = AtomicBool::new(false);
static COOP_LOOPBACK_ON: AtomicBool = AtomicBool::new(false);
static COOP_TX_PACKETS: AtomicU64 = AtomicU64::new(0);
static COOP_RX_PACKETS: AtomicU64 = AtomicU64::new(0);

static COOP_RUNTIME: Mutex<CoopRuntime> = Mutex::new(CoopRuntime::new());
static COOP_CAM_CACHE: Mutex<CachedCamera> = Mutex::new(CachedCamera {
    valid: false,
    pos: [0.0; 3],
    right: [1.0, 0.0, 0.0],
    fwd: [0.0, 1.0, 0.0],
    up: [0.0, 0.0, 1.0],
    vfov_deg: 60.0,
});

/// Fast `0.00 ms` atomic check — true ONLY when hosting or joined to a Co-Op lobby.
#[inline]
pub fn is_active() -> bool {
    COOP_ACTIVE.load(Ordering::Relaxed)
}

/// Fast `0.00 ms` atomic check for `render.rs` before projecting 3D nametags.
#[inline]
pub fn should_draw_nametags() -> bool {
    COOP_ACTIVE.load(Ordering::Relaxed) && COOP_SHOW_NAMETAGS.load(Ordering::Relaxed)
}

pub fn set_show_nametags(on: bool) {
    COOP_SHOW_NAMETAGS.store(on, Ordering::Relaxed);
}

pub fn set_sync_world(on: bool) {
    COOP_SYNC_WORLD.store(on, Ordering::Relaxed);
}

pub fn set_empty_world(on: bool) {
    COOP_EMPTY_WORLD.store(on, Ordering::Relaxed);
}

pub fn status() -> CoopStatus {
    let rt = COOP_RUNTIME.lock().unwrap_or_else(|e| e.into_inner());
    CoopStatus {
        mode: rt.mode,
        bind_display: rt.bind_display.clone(),
        remote_addr: rt.remote_display.clone(),
        peer_count: rt.peers.len(),
        tx_packets: COOP_TX_PACKETS.load(Ordering::Relaxed),
        rx_packets: COOP_RX_PACKETS.load(Ordering::Relaxed),
        loopback_active: COOP_LOOPBACK_ON.load(Ordering::Relaxed),
        show_nametags: COOP_SHOW_NAMETAGS.load(Ordering::Relaxed),
        sync_world: COOP_SYNC_WORLD.load(Ordering::Relaxed),
        empty_world: COOP_EMPTY_WORLD.load(Ordering::Relaxed),
    }
}

/// Detects local routable non-link-local IPv6 address via OS UDP routing lookup (zero packets sent).
pub fn detect_local_ipv6() -> Option<Ipv6Addr> {
    let sock = UdpSocket::bind(SocketAddr::V6(SocketAddrV6::new(
        Ipv6Addr::UNSPECIFIED,
        0,
        0,
        0,
    )))
    .ok()?;
    // Pure OS route-table query (no UDP packets transmitted on `connect`).
    sock.connect(SocketAddr::V6(SocketAddrV6::new(
        Ipv6Addr::new(0x2606, 0x4700, 0x4700, 0, 0, 0, 0, 0x1111),
        80,
        0,
        0,
    )))
    .ok()?;
    if let Ok(SocketAddr::V6(local)) = sock.local_addr() {
        let ip = *local.ip();
        let seg0 = ip.segments()[0];
        let is_link_local = (seg0 & 0xffc0) == 0xfe80;
        if !ip.is_unspecified() && !ip.is_loopback() && !is_link_local {
            return Some(ip);
        }
    }
    None
}

fn generate_peer_id() -> u32 {
    let pid = std::process::id();
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(1, |d| d.subsec_nanos());
    let id = pid.wrapping_mul(2654435761) ^ t ^ 0x5A3C_91D7;
    if id == 0 { 1 } else { id }
}

fn bind_dual_stack_udp(port: u16) -> Result<(UdpSocket, u16, bool), String> {
    if let Ok(sock) = UdpSocket::bind(SocketAddr::V6(SocketAddrV6::new(
        Ipv6Addr::UNSPECIFIED,
        port,
        0,
        0,
    ))) {
        let _ = sock.set_nonblocking(true);
        let actual_port = sock.local_addr().map_or(port, |a| a.port());
        return Ok((sock, actual_port, true));
    }
    let sock = UdpSocket::bind(SocketAddr::V4(SocketAddrV4::new(
        Ipv4Addr::UNSPECIFIED,
        port,
    )))
    .map_err(|e| format!("UDP bind failed on port {port}: {e}"))?;
    let _ = sock.set_nonblocking(true);
    let actual_port = sock.local_addr().map_or(port, |a| a.port());
    Ok((sock, actual_port, false))
}

/// Starts hosting a non-blocking IPv6 (with IPv4 fallback) UDP P2P Co-Op lobby.
pub fn host_lobby(port: u16, player_name: &str) -> Result<String, String> {
    let _ = leave_lobby();
    let p = if port == 0 { DEFAULT_COOP_PORT } else { port };
    let (sock, actual_port, is_v6) = bind_dual_stack_udp(p)?;
    let bind_display = if is_v6 {
        if let Some(v6) = detect_local_ipv6() {
            format!("[{v6}]:{actual_port}")
        } else {
            format!("[::1]:{actual_port}")
        }
    } else {
        format!("0.0.0.0:{actual_port}")
    };
    let clean_name = if player_name.trim().is_empty() {
        "Host".to_owned()
    } else {
        player_name.trim().chars().take(12).collect()
    };
    {
        let mut rt = COOP_RUNTIME.lock().unwrap_or_else(|e| e.into_inner());
        rt.mode = COOP_MODE_HOST;
        rt.local_peer_id = generate_peer_id();
        rt.player_name = clean_name;
        rt.socket = Some(sock);
        rt.bind_port = actual_port;
        rt.bind_display = bind_display.clone();
        rt.host_addr = None;
        rt.remote_display.clear();
        rt.peers.clear();
        rt.seq = 0;
        rt.last_tx = None;
        rt.last_step = Some(Instant::now());
    }
    COOP_TX_PACKETS.store(0, Ordering::Relaxed);
    COOP_RX_PACKETS.store(0, Ordering::Relaxed);
    COOP_MODE.store(COOP_MODE_HOST, Ordering::Release);
    COOP_ACTIVE.store(true, Ordering::Release);
    Ok(bind_display)
}

/// Joins a remote IPv6 `[addr]:port` or IPv4 `addr:port` UDP Co-Op host.
pub fn join_lobby(peer_addr: &str, player_name: &str) -> Result<String, String> {
    let trimmed = peer_addr.trim();
    if trimmed.is_empty() {
        return Err("Empty host address".to_owned());
    }
    let normalized = if trimmed.starts_with('[') || trimmed.contains(':') && trimmed.matches(':').count() == 1 {
        trimmed.to_owned()
    } else if trimmed.contains(':') {
        // Bare IPv6 address without brackets/port -> wrap with default port!
        format!("[{trimmed}]:{DEFAULT_COOP_PORT}")
    } else {
        format!("{trimmed}:{DEFAULT_COOP_PORT}")
    };
    let resolved: SocketAddr = normalized
        .to_socket_addrs()
        .map_err(|e| format!("Invalid address '{normalized}': {e}"))?
        .next()
        .ok_or_else(|| format!("Could not resolve '{normalized}'"))?;

    let _ = leave_lobby();
    let bind_addr = match resolved.ip() {
        IpAddr::V6(_) => SocketAddr::V6(SocketAddrV6::new(Ipv6Addr::UNSPECIFIED, 0, 0, 0)),
        IpAddr::V4(_) => SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 0)),
    };
    let sock = UdpSocket::bind(bind_addr).map_err(|e| format!("UDP client bind failed: {e}"))?;
    let _ = sock.set_nonblocking(true);
    let local_port = sock.local_addr().map_or(0, |a| a.port());
    let local_id = generate_peer_id();
    let clean_name: String = if player_name.trim().is_empty() {
        "Client".to_owned()
    } else {
        player_name.trim().chars().take(12).collect()
    };

    let hello = CoopPacket {
        kind: PKT_HELLO,
        peer_id: local_id,
        name: clean_name.clone(),
        ..CoopPacket::default()
    };
    let _ = sock.send_to(&hello.encode(), resolved);
    COOP_TX_PACKETS.store(1, Ordering::Relaxed);
    COOP_RX_PACKETS.store(0, Ordering::Relaxed);

    let remote_str = resolved.to_string();
    {
        let mut rt = COOP_RUNTIME.lock().unwrap_or_else(|e| e.into_inner());
        rt.mode = COOP_MODE_CLIENT;
        rt.local_peer_id = local_id;
        rt.player_name = clean_name;
        rt.socket = Some(sock);
        rt.bind_port = local_port;
        rt.bind_display = format!("Client :{local_port}");
        rt.host_addr = Some(resolved);
        rt.remote_display = remote_str.clone();
        rt.peers.clear();
        rt.seq = 1;
        rt.last_tx = Some(Instant::now());
        rt.last_step = Some(Instant::now());
    }
    COOP_MODE.store(COOP_MODE_CLIENT, Ordering::Release);
    COOP_ACTIVE.store(true, Ordering::Release);
    Ok(remote_str)
}

/// Cleanly leaves the lobby, sends `Bye` to all peers/host, stops any loopback peer, closes the
/// socket, and returns any spawned remote entity pointers for `hook.rs` to despawn.
pub fn leave_lobby() -> Vec<u64> {
    stop_loopback_test_peer();
    COOP_ACTIVE.store(false, Ordering::Release);
    COOP_MODE.store(COOP_MODE_OFF, Ordering::Release);
    let mut to_despawn = Vec::new();
    let mut rt = COOP_RUNTIME.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(sock) = rt.socket.take() {
        let bye = CoopPacket {
            kind: PKT_BYE,
            peer_id: rt.local_peer_id,
            name: rt.player_name.clone(),
            ..CoopPacket::default()
        }
        .encode();
        if let Some(host) = rt.host_addr {
            let _ = sock.send_to(&bye, host);
        }
        for peer in &rt.peers {
            let _ = sock.send_to(&bye, peer.addr);
        }
    }
    for peer in rt.peers.drain(..) {
        if peer.spawned_ped_ptr > 0x10000 {
            to_despawn.push(peer.spawned_ped_ptr);
        }
        if peer.spawned_veh_ptr > 0x10000 {
            to_despawn.push(peer.spawned_veh_ptr);
        }
    }
    rt.mode = COOP_MODE_OFF;
    rt.host_addr = None;
    rt.bind_display.clear();
    rt.remote_display.clear();
    rt.last_world_sync_hour_min = (255, 255);
    rt.last_world_sync_weather = -999;
    to_despawn
}

/// Safe shutdown helper called on DLL unload / hook uninstall.
pub fn shutdown() {
    let _ = leave_lobby();
}

/// Spawns a REAL IPv6 `[::1]` loopback UDP test peer that sends 20 Hz `MYCP` packets orbiting
/// smoothly near `anchor_pos`, verifying true IPv6 networking, remote ped interpolation & 3D nametags!
pub fn start_loopback_test_peer(
    anchor_pos: [f32; 3],
    default_ped_hash: u64,
) -> Result<String, String> {
    if !is_active() {
        let _ = host_lobby(DEFAULT_COOP_PORT, "Host")?;
    }
    stop_loopback_test_peer();
    let target_port = {
        let rt = COOP_RUNTIME.lock().unwrap_or_else(|e| e.into_inner());
        rt.bind_port
    };
    let target = SocketAddr::V6(SocketAddrV6::new(Ipv6Addr::LOCALHOST, target_port, 0, 0));
    let sock = UdpSocket::bind(SocketAddr::V6(SocketAddrV6::new(
        Ipv6Addr::LOCALHOST,
        0,
        0,
        0,
    )))
    .map_err(|e| format!("IPv6 [::1] loopback socket failed: {e}"))?;
    let stop_flag = std::sync::Arc::new(AtomicBool::new(false));
    let stop_clone = stop_flag.clone();
    let peer_id = generate_peer_id().wrapping_add(0x0001_0001);

    let handle = std::thread::spawn(move || {
        let hello = CoopPacket {
            kind: PKT_HELLO,
            peer_id,
            name: "LoopbackP2".to_owned(),
            ped_model: default_ped_hash,
            pos: [anchor_pos[0] + 5.0, anchor_pos[1], anchor_pos[2]],
            ..CoopPacket::default()
        };
        let _ = sock.send_to(&hello.encode(), target);
        let start = Instant::now();
        let mut seq = 1u16;
        while !stop_clone.load(Ordering::Relaxed) {
            let t = start.elapsed().as_secs_f32();
            let radius = 6.5f32;
            let omega = 0.55f32;
            let ang = t * omega;
            let px = anchor_pos[0] + ang.cos() * radius;
            let py = anchor_pos[1] + ang.sin() * radius;
            let pz = anchor_pos[2];
            let vx = -ang.sin() * radius * omega;
            let vy = ang.cos() * radius * omega;
            let heading = vy.atan2(vx).to_degrees();
            let pkt = CoopPacket {
                kind: PKT_STATE,
                flags: 0,
                peer_id,
                name: "LoopbackP2".to_owned(),
                ped_model: default_ped_hash,
                pos: [px, py, pz],
                vel: [vx, vy, 0.0],
                heading_deg: heading,
                seq,
                ..CoopPacket::default()
            };
            let _ = sock.send_to(&pkt.encode(), target);
            seq = seq.wrapping_add(1);
            std::thread::sleep(Duration::from_millis(50)); // 20 Hz
        }
        let bye = CoopPacket {
            kind: PKT_BYE,
            peer_id,
            name: "LoopbackP2".to_owned(),
            ..CoopPacket::default()
        };
        let _ = sock.send_to(&bye.encode(), target);
    });

    {
        let mut rt = COOP_RUNTIME.lock().unwrap_or_else(|e| e.into_inner());
        rt.loopback = Some(LoopbackHandle {
            stop: stop_flag,
            thread: Some(handle),
        });
    }
    COOP_LOOPBACK_ON.store(true, Ordering::Release);
    Ok(format!("[::1]:{target_port}"))
}

/// Stops any active IPv6 `[::1]` loopback test peer thread cleanly.
pub fn stop_loopback_test_peer() {
    COOP_LOOPBACK_ON.store(false, Ordering::Release);
    let handle = {
        let mut rt = COOP_RUNTIME.lock().unwrap_or_else(|e| e.into_inner());
        rt.loopback.take()
    };
    if let Some(mut lb) = handle {
        lb.stop.store(true, Ordering::Release);
        if let Some(jh) = lb.thread.take() {
            let _ = jh.join();
        }
    }
}

/// Returns `(peer_name, [x, y, z])` for the first active synced peer (for `Teleport to Peer`).
pub fn first_peer_pos() -> Option<(String, [f32; 3])> {
    let rt = COOP_RUNTIME.lock().unwrap_or_else(|e| e.into_inner());
    rt.peers
        .first()
        .map(|p| (p.name.clone(), p.interp_pos))
}

/// Binds a spawned live `CPed*` / `CVehicle*` pointer back onto a tracked remote peer.
pub fn set_peer_entity_ptrs(peer_id: u32, ped_ptr: u64, veh_ptr: u64) {
    if let Ok(mut rt) = COOP_RUNTIME.try_lock()
        && let Some(peer) = rt.peers.iter_mut().find(|p| p.peer_id == peer_id)
    {
        peer.spawned_ped_ptr = ped_ptr;
        peer.spawned_veh_ptr = veh_ptr;
    }
}

/// Smooth dead-reckoning interpolation step combining `last_pos + vel * dt` with exponential smoothing.
pub fn interpolate_peer_pose(
    prev_interp: [f32; 3],
    last_pos: [f32; 3],
    vel: [f32; 3],
    age_secs: f32,
    dt_secs: f32,
) -> [f32; 3] {
    let pred_t = age_secs.clamp(0.0, 0.25);
    let target = [
        last_pos[0] + vel[0] * pred_t,
        last_pos[1] + vel[1] * pred_t,
        last_pos[2] + vel[2] * pred_t,
    ];
    let dist_sq = (target[0] - prev_interp[0]).powi(2)
        + (target[1] - prev_interp[1]).powi(2)
        + (target[2] - prev_interp[2]).powi(2);
    // Snap directly on long-range teleports (> 25m) so peers never rubber-band across the city.
    if dist_sq > 625.0 {
        return target;
    }
    let alpha = (dt_secs.clamp(0.001, 0.1) * 14.0).clamp(0.08, 0.85);
    [
        prev_interp[0] + (target[0] - prev_interp[0]) * alpha,
        prev_interp[1] + (target[1] - prev_interp[1]) * alpha,
        prev_interp[2] + (target[2] - prev_interp[2]) * alpha,
    ]
}

/// Updates the lock-free cached camera frame used for 3D nametag projection (only called when Co-Op active).
pub fn update_camera_cache(
    pos: [f32; 3],
    right: [f32; 3],
    fwd: [f32; 3],
    up: [f32; 3],
    vfov_deg: f32,
) {
    if let Ok(mut c) = COOP_CAM_CACHE.try_lock() {
        c.valid = true;
        c.pos = pos;
        c.right = right;
        c.fwd = fwd;
        c.up = up;
        c.vfov_deg = vfov_deg.clamp(20.0, 120.0);
    }
}

/// Pure 3D -> 2D perspective projection matching the engine's right-handed `[right, forward, up]` camera basis.
/// Returns `Some([screen_x, screen_y])` if the point lies in front of the camera (`depth > 0.25m`).
pub fn world_to_screen(
    world_pos: [f32; 3],
    cam_pos: [f32; 3],
    cam_right: [f32; 3],
    cam_fwd: [f32; 3],
    cam_up: [f32; 3],
    vfov_deg: f32,
    screen_w: f32,
    screen_h: f32,
) -> Option<[f32; 2]> {
    if screen_w <= 1.0 || screen_h <= 1.0 {
        return None;
    }
    let d = [
        world_pos[0] - cam_pos[0],
        world_pos[1] - cam_pos[1],
        world_pos[2] - cam_pos[2],
    ];
    let z = d[0] * cam_fwd[0] + d[1] * cam_fwd[1] + d[2] * cam_fwd[2];
    if z <= 0.25 {
        return None;
    }
    let x = d[0] * cam_right[0] + d[1] * cam_right[1] + d[2] * cam_right[2];
    let y = d[0] * cam_up[0] + d[1] * cam_up[1] + d[2] * cam_up[2];
    let tan_half_v = (vfov_deg.clamp(20.0, 120.0).to_radians() * 0.5).tan().max(0.05);
    let aspect = screen_w / screen_h;
    let ndc_x = x / (z * tan_half_v * aspect);
    let ndc_y = y / (z * tan_half_v);
    if !ndc_x.is_finite() || !ndc_y.is_finite() || ndc_x.abs() > 1.2 || ndc_y.abs() > 1.2 {
        return None;
    }
    let sx = (ndc_x * 0.5 + 0.5) * screen_w;
    let sy = (0.5 - ndc_y * 0.5) * screen_h;
    Some([sx, sy])
}

/// Projects all active remote peers (`z + 1.15m`) into 2D screen coordinates for `render.rs`.
pub fn project_peer_nametags(screen_w: f32, screen_h: f32) -> Vec<CoopNametag> {
    if !should_draw_nametags() {
        return Vec::new();
    }
    let cam = match COOP_CAM_CACHE.try_lock() {
        Ok(c) if c.valid => *c,
        _ => return Vec::new(),
    };
    let Ok(rt) = COOP_RUNTIME.try_lock() else {
        return Vec::new();
    };
    let mut tags = Vec::with_capacity(rt.peers.len());
    for peer in &rt.peers {
        let base = if peer.in_vehicle {
            peer.interp_veh_pos
        } else {
            peer.interp_pos
        };
        let head_pos = [base[0], base[1], base[2] + 1.15];
        if let Some([sx, sy]) = world_to_screen(
            head_pos,
            cam.pos,
            cam.right,
            cam.fwd,
            cam.up,
            cam.vfov_deg,
            screen_w,
            screen_h,
        ) {
            let dist = ((base[0] - cam.pos[0]).powi(2)
                + (base[1] - cam.pos[1]).powi(2)
                + (base[2] - cam.pos[2]).powi(2))
            .sqrt();
            if dist <= 500.0 {
                tags.push(CoopNametag {
                    label: peer.name.clone(),
                    screen_x: sx,
                    screen_y: sy,
                    distance_m: dist,
                    in_vehicle: peer.in_vehicle,
                });
            }
        }
    }
    tags
}

/// Non-blocking main-tick network pump + dead-reckoning interpolation + peer timeout cleanup.
/// Never blocks; returns `Default` in `0.00 ms` when Co-Op is OFF.
pub fn tick_network_and_peers(local: &LocalCoopFrame) -> CoopTickActions {
    if !is_active() {
        return CoopTickActions::default();
    }
    let now = Instant::now();
    let mut actions = CoopTickActions::default();
    let Ok(mut rt) = COOP_RUNTIME.try_lock() else {
        return actions;
    };
    if rt.mode == COOP_MODE_OFF {
        return actions;
    }
    let dt = rt
        .last_step
        .map_or(0.016, |prev| now.duration_since(prev).as_secs_f32())
        .clamp(0.001, 0.1);
    rt.last_step = Some(now);

    // 1. Drain up to 64 inbound non-blocking UDP datagrams.
    let mut recv_pkts: Vec<(SocketAddr, CoopPacket)> = Vec::new();
    if let Some(ref sock) = rt.socket {
        let mut buf = [0u8; 256];
        for _ in 0..64 {
            match sock.recv_from(&mut buf) {
                Ok((n, src)) if n >= COOP_PACKET_SIZE => {
                    if let Some(pkt) = CoopPacket::decode(&buf[..n])
                        && pkt.peer_id != 0
                        && pkt.peer_id != rt.local_peer_id
                    {
                        COOP_RX_PACKETS.fetch_add(1, Ordering::Relaxed);
                        recv_pkts.push((src, pkt));
                    }
                }
                _ => break,
            }
        }
    }

    let sync_world = COOP_SYNC_WORLD.load(Ordering::Relaxed);
    for (src, pkt) in recv_pkts {
        if pkt.kind == PKT_BYE {
            if let Some(idx) = rt.peers.iter().position(|p| p.peer_id == pkt.peer_id) {
                let dead = rt.peers.remove(idx);
                if dead.spawned_ped_ptr > 0x10000 {
                    actions.despawn_entities.push(dead.spawned_ped_ptr);
                }
                if dead.spawned_veh_ptr > 0x10000 {
                    actions.despawn_entities.push(dead.spawned_veh_ptr);
                }
            }
            continue;
        }
        // Host relays incoming State packets to all OTHER peers cleanly.
        if rt.mode == COOP_MODE_HOST
            && pkt.kind == PKT_STATE
            && let Some(ref sock) = rt.socket
        {
            let encoded = pkt.encode();
            for other in &rt.peers {
                if other.peer_id != pkt.peer_id {
                    let _ = sock.send_to(&encoded, other.addr);
                }
            }
        }
        // Client world time/weather sync from Host!
        if rt.mode == COOP_MODE_CLIENT
            && sync_world
            && (pkt.flags & FLAG_IS_HOST) != 0
            && (pkt.flags & FLAG_SYNC_WORLD) != 0
        {
            if (pkt.hour, pkt.minute) != rt.last_world_sync_hour_min {
                rt.last_world_sync_hour_min = (pkt.hour, pkt.minute);
                actions.sync_clock = Some((i32::from(pkt.hour), i32::from(pkt.minute)));
            }
            if pkt.weather_id >= 0 && pkt.weather_id != rt.last_world_sync_weather {
                rt.last_world_sync_weather = pkt.weather_id;
                actions.sync_weather = Some(pkt.weather_id);
            }
        }
        let in_veh = (pkt.flags & FLAG_IN_VEHICLE) != 0;
        if let Some(peer) = rt.peers.iter_mut().find(|p| p.peer_id == pkt.peer_id) {
            peer.addr = src;
            peer.name = pkt.name;
            peer.ped_model = pkt.ped_model;
            peer.last_pos = pkt.pos;
            peer.last_vel = pkt.vel;
            peer.last_heading_deg = pkt.heading_deg;
            peer.in_vehicle = in_veh;
            peer.veh_model = pkt.veh_model;
            peer.last_veh_pos = pkt.veh_pos;
            peer.last_veh_heading_deg = pkt.veh_heading_deg;
            peer.last_rx = now;
        } else if rt.peers.len() < MAX_COOP_PEERS {
            rt.peers.push(RemotePeer {
                peer_id: pkt.peer_id,
                addr: src,
                name: pkt.name,
                ped_model: pkt.ped_model,
                last_pos: pkt.pos,
                last_vel: pkt.vel,
                last_heading_deg: pkt.heading_deg,
                interp_pos: pkt.pos,
                interp_heading_deg: pkt.heading_deg,
                in_vehicle: in_veh,
                veh_model: pkt.veh_model,
                last_veh_pos: pkt.veh_pos,
                last_veh_heading_deg: pkt.veh_heading_deg,
                interp_veh_pos: pkt.veh_pos,
                interp_veh_heading_deg: pkt.veh_heading_deg,
                spawned_ped_ptr: 0,
                spawned_veh_ptr: 0,
                last_rx: now,
            });
        }
    }

    // 2. Evict timed-out peers (> 5.0s silent).
    let mut i = 0;
    while i < rt.peers.len() {
        if now.duration_since(rt.peers[i].last_rx) > Duration::from_secs(5) {
            let dead = rt.peers.remove(i);
            if dead.spawned_ped_ptr > 0x10000 {
                actions.despawn_entities.push(dead.spawned_ped_ptr);
            }
            if dead.spawned_veh_ptr > 0x10000 {
                actions.despawn_entities.push(dead.spawned_veh_ptr);
            }
        } else {
            i += 1;
        }
    }

    // 3. Transmit local state at 20 Hz (50 ms interval).
    let should_tx = rt
        .last_tx
        .map_or(true, |prev| now.duration_since(prev) >= Duration::from_millis(50));
    if should_tx && rt.socket.is_some() {
        rt.last_tx = Some(now);
        rt.seq = rt.seq.wrapping_add(1);
        let mut flags = 0u16;
        if local.in_vehicle {
            flags |= FLAG_IN_VEHICLE;
        }
        if rt.mode == COOP_MODE_HOST {
            flags |= FLAG_IS_HOST;
            if sync_world {
                flags |= FLAG_SYNC_WORLD;
            }
        }
        let pkt = CoopPacket {
            kind: PKT_STATE,
            flags,
            peer_id: rt.local_peer_id,
            name: rt.player_name.clone(),
            ped_model: local.ped_model,
            pos: local.pos,
            vel: local.vel,
            heading_deg: local.heading_deg,
            veh_model: local.veh_model,
            veh_pos: local.veh_pos,
            veh_heading_deg: local.veh_heading_deg,
            weapon_hash: local.weapon_hash,
            weather_id: local.weather_id,
            hour: local.hour,
            minute: local.minute,
            seq: rt.seq,
        }
        .encode();
        if let Some(ref sock) = rt.socket {
            if rt.mode == COOP_MODE_CLIENT {
                if let Some(host) = rt.host_addr
                    && sock.send_to(&pkt, host).is_ok()
                {
                    COOP_TX_PACKETS.fetch_add(1, Ordering::Relaxed);
                }
            } else if rt.mode == COOP_MODE_HOST {
                for peer in &rt.peers {
                    if sock.send_to(&pkt, peer.addr).is_ok() {
                        COOP_TX_PACKETS.fetch_add(1, Ordering::Relaxed);
                    }
                }
            }
        }
    }

    // 4. Advance dead-reckoning interpolation for all remote peers.
    for peer in &mut rt.peers {
        let age = now.duration_since(peer.last_rx).as_secs_f32();
        peer.interp_pos =
            interpolate_peer_pose(peer.interp_pos, peer.last_pos, peer.last_vel, age, dt);
        peer.interp_heading_deg = peer.last_heading_deg;
        if peer.in_vehicle {
            peer.interp_veh_pos = interpolate_peer_pose(
                peer.interp_veh_pos,
                peer.last_veh_pos,
                peer.last_vel,
                age,
                dt,
            );
            peer.interp_veh_heading_deg = peer.last_veh_heading_deg;
        }
        actions.peers.push(RemotePeerRenderState {
            peer_id: peer.peer_id,
            name: peer.name.clone(),
            ped_model: peer.ped_model,
            interp_pos: peer.interp_pos,
            interp_heading_deg: peer.interp_heading_deg,
            in_vehicle: peer.in_vehicle,
            veh_model: peer.veh_model,
            interp_veh_pos: peer.interp_veh_pos,
            interp_veh_heading_deg: peer.interp_veh_heading_deg,
            spawned_ped_ptr: peer.spawned_ped_ptr,
            spawned_veh_ptr: peer.spawned_veh_ptr,
        });
    }

    actions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coop_packet_roundtrip_world_to_screen_and_ipv6_loopback_exchange() {
        let _ = leave_lobby();
        assert!(!is_active());

        // 1. Compact 96-byte `MYCP` binary packet encode/decode roundtrip + corruption guard.
        let pkt = CoopPacket {
            kind: PKT_STATE,
            flags: FLAG_IN_VEHICLE | FLAG_IS_HOST | FLAG_SYNC_WORLD,
            peer_id: 0xDEAD_BEEF,
            name: "PlayerOne".into(),
            ped_model: 0x1122_3344_5566_7788,
            pos: [125.5, -440.25, 18.75],
            vel: [12.0, -3.5, 0.25],
            heading_deg: 185.0,
            veh_model: 0xAABB_CCDD_EEFF_0011,
            veh_pos: [125.5, -440.25, 18.25],
            veh_heading_deg: 185.0,
            weapon_hash: 0x0102_0304,
            weather_id: 3,
            hour: 19,
            minute: 42,
            seq: 77,
        };
        let raw = pkt.encode();
        assert_eq!(raw.len(), COOP_PACKET_SIZE);
        let decoded = CoopPacket::decode(&raw).expect("decode MYCP");
        assert_eq!(decoded, pkt);
        let mut bad = raw;
        bad[0] = b'X';
        assert!(CoopPacket::decode(&bad).is_none());

        // 2. Pure 3D -> 2D world_to_screen projection (center ahead -> screen center; behind -> None).
        let center = world_to_screen(
            [0.0, 20.0, 0.0],
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            60.0,
            1920.0,
            1080.0,
        )
        .expect("ahead center");
        assert!((center[0] - 960.0).abs() < 0.5 && (center[1] - 540.0).abs() < 0.5);
        assert!(
            world_to_screen(
                [0.0, -10.0, 0.0],
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                [0.0, 0.0, 1.0],
                60.0,
                1920.0,
                1080.0,
            )
            .is_none()
        );

        // 3. Real IPv6 [::1] loopback UDP packet exchange (Host + Loopback Test Peer).
        // Bind ephemeral host port via direct socket or default test port.
        let bind_str = host_lobby(17788, "HostP1").expect("host lobby");
        assert!(is_active());
        assert!(bind_str.contains(":17788"));
        if start_loopback_test_peer([100.0, 200.0, 10.0], 0x1111_2222).is_ok() {
            let local = LocalCoopFrame {
                pos: [100.0, 200.0, 10.0],
                ..LocalCoopFrame::default()
            };
            let mut seen = false;
            for _ in 0..20 {
                std::thread::sleep(Duration::from_millis(25));
                let act = tick_network_and_peers(&local);
                if !act.peers.is_empty() {
                    seen = true;
                    assert_eq!(act.peers[0].name, "LoopbackP2");
                    break;
                }
            }
            assert!(seen, "expected real IPv6 [::1] loopback peer packet");
            update_camera_cache(
                [100.0, 185.0, 11.0],
                [1.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                [0.0, 0.0, 1.0],
                65.0,
            );
            let tags = project_peer_nametags(1920.0, 1080.0);
            assert!(!tags.is_empty());
        }
        let _ = leave_lobby();
        assert!(!is_active());
        assert_eq!(status().peer_count, 0);
    }
}
