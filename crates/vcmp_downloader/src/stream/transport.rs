// Pure-Rust client subset of SLikeNet/RakNet used by VC:MP.
// Implements the offline handshake, datagram/ACK/NAK handling, reliable
// (ordered/unordered) delivery, fragmentation/reassembly and the 0.4.7.0
// UDP bit-shift zlib layer.
use crate::protocols::Version;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::io::Write;
use std::net::{SocketAddr, ToSocketAddrs, UdpSocket};
use std::time::{Duration, Instant};

const OFFLINE_MAGIC: [u8; 16] = [
    0x00, 0xFF, 0xFF, 0x00, 0xFE, 0xFE, 0xFE, 0xFE, 0xFD, 0xFD, 0xFD, 0xFD, 0x12, 0x34, 0x56, 0x78,
];
const UDP_HEADER_SIZE: u16 = 28;
const MTU_SIZES: [u16; 3] = [1492, 1200, 576];
const MAX_MTU: u16 = 1492;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reliability {
    Reliable = 2,
    ReliableOrdered = 3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Handshake,
    Connecting,
    Connected,
}

struct ResendItem {
    datagram: u32,
    internal: Vec<u8>,
    next_resend: Instant,
    times: u32,
}

struct InternalPacket {
    reliability: u8,
    data_bit_len: usize,
    reliable_number: u32,
    ordering_index: u32,
    ordering_channel: u8,
    split_count: u32,
    split_id: u16,
    split_index: u32,
    data: Vec<u8>,
}

struct SplitAssembly {
    count: u32,
    frags: BTreeMap<u32, InternalPacket>,
    bytes_received: u64,
}

#[derive(Clone, Debug)]
pub struct MessageProgress {
    pub reliability: u8,
    pub ordering_channel: u8,
    pub ordering_index: u32,
    pub split_id: u16,
    pub part_index: u32,
    pub part_count: u32,
    pub fragments_received: u32,
    pub bytes_received: u64,
    // Present only for the event that carries fragment index 0.
    pub first_fragment: Option<Vec<u8>>,
}

pub struct Transport {
    pub version: Version,
    socket: UdpSocket,
    server: SocketAddr,
    state: State,
    client_guid: u64,
    password: Vec<u8>,
    mtu: u16,
    compression_enabled: bool,
    start: Instant,
    last_handshake_send: Instant,
    handshake_attempt: u32,
    next_datagram: u32,
    next_reliable: u32,
    next_split_id: u16,
    ordered_write: [u32; 32],
    ordered_read: [u32; 32],
    ordered_pending: Vec<BTreeMap<u32, Vec<u8>>>,
    received_base: u32,
    received_seen: HashSet<u32>,
    splits: BTreeMap<u16, SplitAssembly>,
    resend: Vec<ResendItem>,
    ack_pending: BTreeSet<u32>,
    last_rx: Instant,
    last_reliable_send: Instant,
    dead_reported: bool,
    outbox: Vec<Vec<u8>>,
    progress_outbox: Vec<MessageProgress>,
    pub connected: bool,
    pub last_error: Option<String>,
    pub handshake_error: Option<String>,
}

fn read_u24_le(data: &[u8], off: usize) -> Option<u32> {
    if off + 3 > data.len() {
        return None;
    }
    Some(data[off] as u32 | ((data[off + 1] as u32) << 8) | ((data[off + 2] as u32) << 16))
}

fn push_u24_le(out: &mut Vec<u8>, value: u32) {
    out.push((value & 0xFF) as u8);
    out.push(((value >> 8) & 0xFF) as u8);
    out.push(((value >> 16) & 0xFF) as u8);
}

fn serialize_socket_address(addr: SocketAddr) -> Vec<u8> {
    let mut out = Vec::with_capacity(7);
    out.push(4);
    if let SocketAddr::V4(v4) = addr {
        for b in v4.ip().octets() {
            out.push(!b);
        }
        out.extend_from_slice(&v4.port().to_be_bytes());
    } else {
        out.extend_from_slice(&[0, 0, 0, 0, 0, 0]);
    }
    out
}

#[cfg(unix)]
fn tune_socket(socket: &UdpSocket) {
    use std::os::fd::AsRawFd;
    let fd = socket.as_raw_fd();
    let rcv: libc::c_int = 1024 * 256;
    let snd: libc::c_int = 1024 * 16;
    unsafe {
        let _ = libc::setsockopt(
            fd,
            libc::SOL_SOCKET,
            libc::SO_RCVBUF,
            &rcv as *const _ as *const libc::c_void,
            std::mem::size_of::<libc::c_int>() as libc::socklen_t,
        );
        let _ = libc::setsockopt(
            fd,
            libc::SOL_SOCKET,
            libc::SO_SNDBUF,
            &snd as *const _ as *const libc::c_void,
            std::mem::size_of::<libc::c_int>() as libc::socklen_t,
        );
    }
}

#[cfg(not(unix))]
fn tune_socket(_socket: &UdpSocket) {}

impl Transport {
    pub fn connect(
        version: Version,
        host: &str,
        port: u16,
        password: &[u8],
    ) -> Result<Self, String> {
        let addr = (host, port)
            .to_socket_addrs()
            .map_err(|e| format!("cannot resolve {}:{}: {}", host, port, e))?
            .find(|a| a.is_ipv4())
            .ok_or_else(|| format!("no IPv4 address for {}", host))?;
        let socket = UdpSocket::bind("0.0.0.0:0").map_err(|e| format!("bind failed: {}", e))?;
        socket
            .set_nonblocking(true)
            .map_err(|e| format!("nonblocking failed: {}", e))?;
        tune_socket(&socket);
        let now = Instant::now();
        let guid = make_guid();
        let mut password = password.to_vec();
        password.push(0);
        let mut t = Transport {
            version,
            socket,
            server: addr,
            state: State::Handshake,
            client_guid: guid,
            password,
            mtu: MTU_SIZES[0],
            compression_enabled: false,
            start: now,
            last_handshake_send: now - Duration::from_secs(10),
            handshake_attempt: 0,
            next_datagram: 0,
            next_reliable: 0,
            next_split_id: 0,
            ordered_write: [0; 32],
            ordered_read: [0; 32],
            ordered_pending: (0..32).map(|_| BTreeMap::new()).collect(),
            received_base: 0,
            received_seen: HashSet::new(),
            splits: BTreeMap::new(),
            resend: Vec::new(),
            ack_pending: BTreeSet::new(),
            last_rx: now,
            last_reliable_send: now,
            dead_reported: false,
            outbox: Vec::new(),
            progress_outbox: Vec::new(),
            connected: false,
            last_error: None,
            handshake_error: None,
        };
        t.send_request1(MTU_SIZES[0]);
        Ok(t)
    }

    pub fn elapsed_ms(&self) -> u32 {
        self.start.elapsed().as_millis() as u32
    }

    fn make_request1(&self, mtu: u16) -> Vec<u8> {
        let mut p = Vec::with_capacity((mtu - UDP_HEADER_SIZE) as usize);
        p.push(0x05);
        p.extend_from_slice(&OFFLINE_MAGIC);
        p.push(self.version.protocol_version());
        let target = (mtu - UDP_HEADER_SIZE) as usize;
        p.resize(target, 0);
        p
    }

    fn send_request1(&mut self, mtu: u16) {
        let p = self.make_request1(mtu);
        self.send_raw(&p);
        self.last_handshake_send = Instant::now();
    }

    fn system_address_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(7);
        out.push(4);
        if let SocketAddr::V4(v4) = self.server {
            for b in v4.ip().octets() {
                out.push(!b);
            }
            out.extend_from_slice(&v4.port().to_be_bytes());
        } else {
            out.extend_from_slice(&[0, 0, 0, 0, 0, 0]);
        }
        out
    }

    fn send_request2(&mut self, mtu: u16) {
        let mut p = Vec::new();
        p.push(0x07);
        p.extend_from_slice(&OFFLINE_MAGIC);
        p.extend_from_slice(&self.system_address_bytes());
        p.extend_from_slice(&mtu.to_be_bytes());
        p.extend_from_slice(&self.client_guid.to_be_bytes());
        self.send_raw(&p);
    }

    fn send_raw(&self, data: &[u8]) {
        let payload: Vec<u8>;
        let bytes: &[u8] = if self.compression_enabled && self.version.uses_udp_compression() {
            payload = compress_0470(data);
            &payload
        } else {
            data
        };
        let _ = self.socket.send_to(bytes, self.server);
    }

    fn handle_reply1(&mut self, data: &[u8]) {
        if self.state != State::Handshake {
            return;
        }
        if data.len() < 28 || data[0] != 0x06 {
            return;
        }
        if data[1..17] != OFFLINE_MAGIC[..] {
            return;
        }
        let has_security = data[25];
        if has_security != 0 {
            self.handshake_error = Some("server requires RakNet security".to_string());
            return;
        }
        let mtu = u16::from_be_bytes([data[26], data[27]]);
        if mtu >= 576 {
            self.mtu = mtu.min(MAX_MTU);
        }
        self.send_request2(mtu);
    }

    fn handle_reply2(&mut self, data: &[u8]) {
        if data.len() < 35 || data[0] != 0x08 {
            return;
        }
        if data[1..17] != OFFLINE_MAGIC[..] {
            return;
        }
        if data[25] != 4 {
            return;
        }
        let mtu = u16::from_be_bytes([data[32], data[33]]);
        self.mtu = if mtu > 576 { mtu.min(MAX_MTU) } else { 576 };
        let do_security = (data[34] & 0x80) != 0;
        if do_security {
            self.handshake_error = Some("server requires RakNet security".to_string());
            return;
        }
        if self.state != State::Handshake {
            return;
        }
        self.state = State::Connecting;
        self.compression_enabled = self.version.uses_udp_compression();
        let mut body = Vec::new();
        body.push(0x09);
        body.extend_from_slice(&self.client_guid.to_be_bytes());
        body.extend_from_slice(&(self.elapsed_ms() as u64).to_be_bytes());
        body.push(0);
        body.extend_from_slice(&self.password);
        self.send_message_internal(body, Reliability::Reliable, 0);
    }

    fn parse_ack_ranges(data: &[u8]) -> Option<Vec<(u32, u32)>> {
        if data.len() < 3 {
            return None;
        }
        let has_band = (data[0] & 0x20) != 0;
        let mut off = 1usize;
        if has_band {
            off += 4;
        }
        if off + 2 > data.len() {
            return None;
        }
        let count = u16::from_be_bytes([data[off], data[off + 1]]) as usize;
        off += 2;
        let mut ranges = Vec::with_capacity(count.min(1024));
        for _ in 0..count {
            if off >= data.len() {
                return None;
            }
            let single = data[off] != 0;
            off += 1;
            let min = read_u24_le(data, off)?;
            off += 3;
            let max = if single {
                min
            } else {
                let m = read_u24_le(data, off)?;
                off += 3;
                m
            };
            if max < min {
                return None;
            }
            ranges.push((min, max));
        }
        Some(ranges)
    }

    fn handle_ack(&mut self, data: &[u8]) {
        let ranges = match Self::parse_ack_ranges(data) {
            Some(r) => r,
            None => return,
        };
        self.resend.retain(|item| {
            !ranges
                .iter()
                .any(|&(min, max)| item.datagram >= min && item.datagram <= max)
        });
    }

    fn parse_nak_ranges(data: &[u8]) -> Option<Vec<(u32, u32)>> {
        if data.len() < 3 {
            return None;
        }
        let count = u16::from_be_bytes([data[1], data[2]]) as usize;
        let mut off = 3usize;
        let mut ranges = Vec::with_capacity(count.min(1024));
        for _ in 0..count {
            if off >= data.len() {
                return None;
            }
            let single = data[off] != 0;
            off += 1;
            let min = read_u24_le(data, off)?;
            off += 3;
            let max = if single {
                min
            } else {
                let m = read_u24_le(data, off)?;
                off += 3;
                m
            };
            if max < min {
                return None;
            }
            ranges.push((min, max));
        }
        Some(ranges)
    }

    fn handle_nak(&mut self, data: &[u8]) {
        let ranges = match Self::parse_nak_ranges(data) {
            Some(r) => r,
            None => return,
        };
        let now = Instant::now();
        for item in self.resend.iter_mut() {
            if ranges
                .iter()
                .any(|&(min, max)| item.datagram >= min && item.datagram <= max)
            {
                item.next_resend = now;
            }
        }
    }

    fn handle_data(&mut self, data: &[u8]) {
        if data.len() < 4 {
            return;
        }
        if (data[0] & 0x80) == 0 || (data[0] & 0x60) != 0 {
            return;
        }
        let datagram = match read_u24_le(data, 1) {
            Some(v) => v,
            None => return,
        };
        self.ack_pending.insert(datagram);
        let mut off = 4usize;
        while off < data.len() {
            match parse_internal_packet(data, &mut off) {
                Some(p) => self.handle_internal_packet(p),
                None => break,
            }
        }
    }

    fn mark_reliable(&mut self, num: u32) -> bool {
        let diff = num.wrapping_sub(self.received_base) as i32;
        if diff < 0 {
            return false;
        }
        if self.received_seen.contains(&num) {
            return false;
        }
        self.received_seen.insert(num);
        while self.received_seen.remove(&self.received_base) {
            self.received_base = self.received_base.wrapping_add(1);
        }
        true
    }

    fn handle_internal_packet(&mut self, p: InternalPacket) {
        match p.reliability {
            0 | 1 => {
                if p.reliability == 1 {
                    // Sequenced unreliable: best effort, deliver immediately.
                }
                if !p.data.is_empty() {
                    self.deliver(p.data);
                }
            }
            2..=4 => {
                if !self.mark_reliable(p.reliable_number) {
                    return;
                }
                let assembled = if p.split_count > 0 {
                    self.insert_split(p)
                } else {
                    Some(p)
                };
                if let Some(msg) = assembled {
                    if msg.reliability == 3 || msg.reliability == 4 {
                        self.deliver_ordered(msg);
                    } else if !msg.data.is_empty() {
                        self.deliver(msg.data);
                    }
                }
            }
            _ => {}
        }
    }

    fn insert_split(&mut self, p: InternalPacket) -> Option<InternalPacket> {
        if p.split_count == 0 || p.split_count > 1_000_000 || p.split_index >= p.split_count {
            return None;
        }
        let id = p.split_id;
        let count = p.split_count;
        let idx = p.split_index;
        let data_len = p.data.len() as u64;
        let reliability = p.reliability;
        let ordering_channel = p.ordering_channel;
        let ordering_index = p.ordering_index;
        let first_fragment = if idx == 0 { Some(p.data.clone()) } else { None };
        let mut progress: Option<MessageProgress> = None;
        let complete;
        {
            let entry = self.splits.entry(id).or_insert_with(|| SplitAssembly {
                count,
                frags: BTreeMap::new(),
                bytes_received: 0,
            });
            if entry.count != count || entry.frags.contains_key(&idx) {
                return None;
            }
            entry.frags.insert(idx, p);
            entry.bytes_received = entry.bytes_received.saturating_add(data_len);
            complete = entry.frags.len() as u32 == entry.count;
            if !complete {
                progress = Some(MessageProgress {
                    reliability,
                    ordering_channel,
                    ordering_index,
                    split_id: id,
                    part_index: idx,
                    part_count: count,
                    fragments_received: entry.frags.len() as u32,
                    bytes_received: entry.bytes_received,
                    first_fragment,
                });
            }
        }
        if let Some(pr) = progress {
            self.progress_outbox.push(pr);
        }
        if !complete {
            return None;
        }
        let assembly = self.splits.remove(&id)?;
        let mut data = Vec::new();
        let mut bits = 0usize;
        let mut reliability = 0u8;
        let mut ordering_index = 0u32;
        let mut ordering_channel = 0u8;
        for (i, (_, frag)) in assembly.frags.iter().enumerate() {
            if i == 0 {
                reliability = frag.reliability;
                ordering_index = frag.ordering_index;
                ordering_channel = frag.ordering_channel;
            }
            bits += frag.data_bit_len;
            data.extend_from_slice(&frag.data);
        }
        Some(InternalPacket {
            reliability,
            data_bit_len: bits,
            reliable_number: 0,
            ordering_index,
            ordering_channel,
            split_count: 0,
            split_id: 0,
            split_index: 0,
            data,
        })
    }

    fn deliver_ordered(&mut self, msg: InternalPacket) {
        let ch = msg.ordering_channel as usize;
        if ch >= 32 {
            return;
        }
        let expected = self.ordered_read[ch];
        let idx = msg.ordering_index;
        if idx == expected {
            if !msg.data.is_empty() {
                self.deliver(msg.data);
            }
            let mut next = expected.wrapping_add(1) & 0xFFFFFF;
            self.ordered_read[ch] = next;
            while let Some(data) = self.ordered_pending[ch].remove(&next) {
                if !data.is_empty() {
                    self.deliver(data);
                }
                next = next.wrapping_add(1) & 0xFFFFFF;
                self.ordered_read[ch] = next;
            }
        } else if (idx.wrapping_sub(expected) & 0xFFFFFF) < 0x800000 {
            self.ordered_pending[ch].entry(idx).or_insert(msg.data);
        }
    }

    fn deliver(&mut self, data: Vec<u8>) {
        if !data.is_empty() && data[0] == self.version.ids().connection_accepted {
            if !self.connected
                && let Some(payload) = self.build_new_incoming(&data)
            {
                self.send_message_internal(payload, Reliability::ReliableOrdered, 0);
            }
            self.connected = true;
            self.state = State::Connected;
        }
        self.outbox.push(data);
    }

    // Client must echo ID_NEW_INCOMING_CONNECTION after the server accepts the
    // connection; the server only switches the peer into CONNECTED afterwards.
    fn build_new_incoming(&self, accepted: &[u8]) -> Option<Vec<u8>> {
        if accepted.len() < 96 {
            return None;
        }
        let mut p = Vec::with_capacity(94);
        p.push(self.version.ids().new_incoming_connection);
        p.extend_from_slice(&self.system_address_bytes());
        let local = self
            .socket
            .local_addr()
            .ok()
            .map(serialize_socket_address)
            .unwrap_or_else(|| vec![4, 0, 0, 0, 0, 0, 0]);
        p.extend_from_slice(&local);
        for _ in 1..10 {
            p.extend_from_slice(&[0x04, 0xFF, 0xFF, 0xFF, 0xFF, 0x00, 0x00]);
        }
        p.extend_from_slice(&accepted[88..96]);
        p.extend_from_slice(&(self.elapsed_ms() as u64).to_be_bytes());
        Some(p)
    }

    fn next_datagram_number(&mut self) -> u32 {
        let v = self.next_datagram;
        self.next_datagram = (self.next_datagram + 1) & 0xFFFFFF;
        v
    }

    fn next_reliable_number(&mut self) -> u32 {
        let v = self.next_reliable;
        self.next_reliable = (self.next_reliable + 1) & 0xFFFFFF;
        v
    }

    fn send_datagram(&mut self, internal: Vec<u8>, reliable: bool) {
        let datagram = self.next_datagram_number();
        let mut data = Vec::with_capacity(4 + internal.len());
        data.push(0x84);
        push_u24_le(&mut data, datagram);
        data.extend_from_slice(&internal);
        self.send_raw(&data);
        if reliable {
            let now = Instant::now();
            self.resend.push(ResendItem {
                datagram,
                internal,
                next_resend: now + Duration::from_millis(400),
                times: 1,
            });
        }
    }

    fn max_chunk_size(&self) -> usize {
        let payload = self.mtu.saturating_sub(UDP_HEADER_SIZE) as usize;
        payload.saturating_sub(13 + 23).max(64)
    }

    pub fn send_message(
        &mut self,
        payload: Vec<u8>,
        reliability: Reliability,
        channel: u8,
    ) -> Result<(), String> {
        self.send_message_internal(payload, reliability, channel);
        Ok(())
    }

    fn send_message_internal(&mut self, payload: Vec<u8>, reliability: Reliability, channel: u8) {
        if payload.is_empty() {
            return;
        }
        self.last_reliable_send = Instant::now();
        let rel = reliability as u8;
        let ordered = reliability == Reliability::ReliableOrdered;
        let ordering_index = if ordered {
            let ch = (channel as usize) & 31;
            let v = self.ordered_write[ch];
            self.ordered_write[ch] = (v + 1) & 0xFFFFFF;
            v
        } else {
            0
        };
        let max_chunk = self.max_chunk_size();
        let split = payload.len() > max_chunk;
        let split_count = if split {
            payload.len().div_ceil(max_chunk) as u32
        } else {
            0
        };
        let split_id = if split {
            let id = self.next_split_id;
            self.next_split_id = self.next_split_id.wrapping_add(1);
            id
        } else {
            0
        };
        let chunks: Vec<&[u8]> = if split {
            payload.chunks(max_chunk).collect()
        } else {
            vec![&payload[..]]
        };
        for (i, chunk) in chunks.iter().enumerate() {
            let reliable_num = self.next_reliable_number();
            let mut p = Vec::with_capacity(32 + chunk.len());
            let has_split = split;
            let flag = (rel << 5) | if has_split { 0x10 } else { 0 };
            p.push(flag);
            let bit_len = (chunk.len() * 8) as u16;
            p.extend_from_slice(&bit_len.to_be_bytes());
            if rel == 2 || rel == 3 || rel == 4 {
                push_u24_le(&mut p, reliable_num);
            }
            if rel == 1 || rel == 3 || rel == 4 {
                push_u24_le(&mut p, ordering_index);
                p.push(channel);
            }
            if has_split {
                p.extend_from_slice(&split_count.to_be_bytes());
                p.extend_from_slice(&split_id.to_be_bytes());
                p.extend_from_slice(&(i as u32).to_be_bytes());
            }
            p.extend_from_slice(chunk);
            self.send_datagram(p, true);
        }
    }

    fn resend_due(&mut self) {
        let now = Instant::now();
        let count = self.resend.len();
        for i in 0..count {
            if i >= self.resend.len() {
                break;
            }
            if self.resend[i].next_resend > now {
                continue;
            }
            let mut internal = self.resend[i].internal.clone();
            let datagram = self.next_datagram_number();
            let mut data = Vec::with_capacity(4 + internal.len());
            data.push(0x84);
            push_u24_le(&mut data, datagram);
            data.extend_from_slice(&internal);
            self.send_raw(&data);
            let item = &mut self.resend[i];
            item.datagram = datagram;
            item.times = item.times.saturating_add(1);
            let backoff = 400u64.saturating_mul(1u64 << item.times.min(4));
            item.next_resend = now + Duration::from_millis(backoff.min(4000));
            internal.clear();
        }
    }

    fn flush_acks(&mut self) {
        if self.ack_pending.is_empty() {
            return;
        }
        let numbers: Vec<u32> = self.ack_pending.iter().copied().collect();
        let mut ranges: Vec<(u32, u32)> = Vec::new();
        for n in numbers {
            if let Some(last) = ranges.last_mut()
                && n == last.1.wrapping_add(1)
            {
                last.1 = n;
                continue;
            }
            ranges.push((n, n));
        }
        let mut p = Vec::new();
        p.push(0xC0);
        p.extend_from_slice(&(ranges.len() as u16).to_be_bytes());
        for (min, max) in ranges {
            if min == max {
                p.push(1);
                push_u24_le(&mut p, min);
            } else {
                p.push(0);
                push_u24_le(&mut p, min);
                push_u24_le(&mut p, max);
            }
        }
        self.send_raw(&p);
        self.ack_pending.clear();
    }

    fn handshake_tick(&mut self) {
        if self.state != State::Handshake || self.handshake_error.is_some() {
            return;
        }
        if self.last_handshake_send.elapsed() >= Duration::from_millis(500) {
            let idx = (self.handshake_attempt as usize) % MTU_SIZES.len();
            self.handshake_attempt = self.handshake_attempt.wrapping_add(1);
            self.send_request1(MTU_SIZES[idx]);
        }
    }

    pub fn take_progress(&mut self) -> Vec<MessageProgress> {
        std::mem::take(&mut self.progress_outbox)
    }

    // Drains the socket, delivers finished messages, ACKs received datagrams and
    // sends any reliable retransmissions that are due.
    pub fn poll(&mut self) -> Vec<Vec<u8>> {
        self.resend_due();
        let mut buf = [0u8; 65536];
        loop {
            match self.socket.recv_from(&mut buf) {
                Ok((len, src)) => {
                    if src.ip() != self.server.ip() {
                        continue;
                    }
                    self.last_rx = Instant::now();
                    let raw = &buf[..len];
                    if let Some(data) = self.maybe_decompress(raw) {
                        self.handle_incoming(&data);
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(_) => break,
            }
        }
        self.flush_acks();
        self.handshake_tick();
        if self.state == State::Connected {
            if !self.dead_reported
                && !self.resend.is_empty()
                && self.last_rx.elapsed() >= Duration::from_secs(30)
            {
                self.dead_reported = true;
                let lost = self.version.ids().connection_lost;
                self.outbox.push(vec![lost]);
            }
            if self.resend.is_empty()
                && self.last_reliable_send.elapsed() >= Duration::from_secs(15)
            {
                let mut ping = Vec::with_capacity(9);
                ping.push(0u8);
                ping.extend_from_slice(&(self.elapsed_ms() as u64).to_be_bytes());
                self.send_message_internal(ping, Reliability::Reliable, 0);
            }
        }
        std::mem::take(&mut self.outbox)
    }

    fn maybe_decompress(&self, raw: &[u8]) -> Option<Vec<u8>> {
        if !(self.compression_enabled && self.version.uses_udp_compression()) {
            return Some(raw.to_vec());
        }
        if raw.len() >= 10 && raw[0] == 0 {
            return decompress_0470(raw);
        }
        Some(raw.to_vec())
    }

    fn handle_incoming(&mut self, data: &[u8]) {
        if data.is_empty() {
            return;
        }
        let id = data[0];
        if id < 0x80 {
            match id {
                0x06 => self.handle_reply1(data),
                0x08 => self.handle_reply2(data),
                // Offline connection-attempt failure packets.
                0x11 | 0x12 | 0x14 | 0x1A | 0x1B => self.deliver(data.to_vec()),
                _ => {}
            }
            return;
        }
        if (data[0] & 0x40) != 0 {
            self.handle_ack(data);
        } else if (data[0] & 0x20) != 0 {
            self.handle_nak(data);
        } else if (data[0] & 0x80) != 0 {
            self.handle_data(data);
        }
    }
}

fn parse_internal_packet(data: &[u8], off: &mut usize) -> Option<InternalPacket> {
    if *off >= data.len() {
        return None;
    }
    let flag = data[*off];
    *off += 1;
    let reliability = (flag >> 5) & 7;
    let has_split = (flag & 0x10) != 0;
    if *off + 2 > data.len() {
        return None;
    }
    let bit_len = u16::from_be_bytes([data[*off], data[*off + 1]]) as usize;
    *off += 2;
    if flag == 0 && bit_len == 0 {
        return None;
    }
    let mut reliable_number = 0u32;
    if reliability == 2 || reliability == 3 || reliability == 4 {
        reliable_number = read_u24_le(data, *off)?;
        *off += 3;
    }
    if reliability == 1 || reliability == 4 {
        *off += 3;
        if *off > data.len() {
            return None;
        }
    }
    let mut ordering_index = 0u32;
    let mut ordering_channel = 0u8;
    if reliability == 1 || reliability == 3 || reliability == 4 {
        ordering_index = read_u24_le(data, *off)?;
        *off += 3;
        if *off >= data.len() {
            return None;
        }
        ordering_channel = data[*off];
        *off += 1;
    }
    let mut split_count = 0u32;
    let mut split_id = 0u16;
    let mut split_index = 0u32;
    if has_split {
        if *off + 10 > data.len() {
            return None;
        }
        split_count =
            u32::from_be_bytes([data[*off], data[*off + 1], data[*off + 2], data[*off + 3]]);
        *off += 4;
        split_id = u16::from_be_bytes([data[*off], data[*off + 1]]);
        *off += 2;
        split_index =
            u32::from_be_bytes([data[*off], data[*off + 1], data[*off + 2], data[*off + 3]]);
        *off += 4;
    }
    let bytes = bit_len.div_ceil(8);
    if *off + bytes > data.len() {
        return None;
    }
    let payload = data[*off..*off + bytes].to_vec();
    *off += bytes;
    Some(InternalPacket {
        reliability,
        data_bit_len: bit_len,
        reliable_number,
        ordering_index,
        ordering_channel,
        split_count,
        split_id,
        split_index,
        data: payload,
    })
}

fn make_guid() -> u64 {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x123456789ABCDEF0);
    let pid = std::process::id() as u64;
    let v = nanos ^ (pid << 32) ^ 0x9E3779B97F4A7C15;
    if v == 0 { 1 } else { v }
}

pub fn compress_0470(payload: &[u8]) -> Vec<u8> {
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    if encoder.write_all(payload).is_err() {
        return Vec::new();
    }
    let comp = match encoder.finish() {
        Ok(c) => c,
        Err(_) => return Vec::new(),
    };
    let len = payload.len();
    let outlen = comp.len();
    let mut out = Vec::with_capacity(8 + outlen + 1);
    out.extend_from_slice(&((len / 2) as u32).to_be_bytes());
    let mut w2 = (outlen / 4) as u32;
    if !len.is_multiple_of(2) {
        w2 |= 0x8000_0000;
    }
    out.extend_from_slice(&w2.to_be_bytes());
    let mut rem = ((outlen % 4) as u8) * 0x40;
    for &b in &comp {
        let carry = b & 3;
        out.push((b >> 2) | rem);
        rem = carry << 6;
    }
    out.push(rem);
    out
}

pub fn decompress_0470(raw: &[u8]) -> Option<Vec<u8>> {
    if raw.len() < 10 || raw[0] != 0 {
        return None;
    }
    let w1 = u32::from_be_bytes([raw[0], raw[1], raw[2], raw[3]]);
    let orig_len = (w1 as usize) * 2 + ((raw[4] >> 7) as usize);
    let w2 = u32::from_be_bytes([raw[4], raw[5], raw[6], raw[7]]) & 0x7FFF_FFFF;
    let comp_len = (w2 as usize) * 4 + (((raw[8] & 0xC0) >> 6) as usize);
    if orig_len == 0 || comp_len < 2 || comp_len + 9 > raw.len() || orig_len > 4 * 1024 * 1024 {
        return None;
    }
    let mut comp = vec![0u8; comp_len];
    for i in 0..comp_len {
        let a = raw[8 + i] & 0x3F;
        let b = if 9 + i < raw.len() {
            (raw[9 + i] & 0xC0) >> 6
        } else {
            0
        };
        comp[i] = (a << 2) | b;
    }
    let mut decoder = flate2::read::ZlibDecoder::new(&comp[..]);
    let mut out = Vec::with_capacity(orig_len);
    std::io::Read::read_to_end(&mut decoder, &mut out).ok()?;
    if out.len() != orig_len {
        return None;
    }
    Some(out)
}
