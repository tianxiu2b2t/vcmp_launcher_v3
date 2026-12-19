use crate::stream::bitstream::{BitReader, BitWriter};
use crate::stream::string_codec::encode_string;
use std::io::Read;

#[path = "04rel004.rs"]
pub mod rel004;
#[path = "04rel006.rs"]
pub mod rel006;
#[path = "0_4_7_0.rs"]
pub mod v0470;
#[path = "0_4_7_1.rs"]
pub mod v0471;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Version {
    V0471,
    V0470,
    Rel004,
    Rel006,
}

impl Version {
    pub fn parse(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "0471" | "0.4.7.1" | "vcmpbot" => Some(Version::V0471),
            "0470" | "0.4.7.0" | "vcmpbot_0470" => Some(Version::V0470),
            "rel004" | "04rel004" | "vcmpbot_old" => Some(Version::Rel004),
            "rel006" | "04rel006" | "vcmpbot_rel006" => Some(Version::Rel006),
            _ => None,
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Version::V0471 => "VC:MP 0.4.7.1",
            Version::V0470 => "VC:MP 0.4.7.0",
            Version::Rel004 => "VC:MP 04rel004",
            Version::Rel006 => "VC:MP 04rel006",
        }
    }

    pub fn protocol_version(&self) -> u8 {
        match self {
            Version::V0471 => v0471::PROTOCOL_VERSION,
            Version::V0470 => v0470::PROTOCOL_VERSION,
            Version::Rel004 => rel004::PROTOCOL_VERSION,
            Version::Rel006 => rel006::PROTOCOL_VERSION,
        }
    }

    pub fn uses_udp_compression(&self) -> bool {
        matches!(self, Version::V0470)
    }

    pub fn is_old_join(&self) -> bool {
        !matches!(self, Version::V0471)
    }

    pub fn join_net_version(&self) -> u32 {
        match self {
            Version::V0471 => v0471::NET_VERSION,
            Version::V0470 => v0470::NET_VERSION,
            Version::Rel004 => rel004::NET_VERSION,
            Version::Rel006 => rel006::NET_VERSION,
        }
    }

    pub fn join_build_version(&self) -> u32 {
        match self {
            Version::V0471 => v0471::BUILD_VERSION,
            Version::V0470 => v0470::BUILD_VERSION,
            Version::Rel004 => rel004::BUILD_VERSION,
            Version::Rel006 => rel006::BUILD_VERSION,
        }
    }

    pub fn ids(&self) -> MsgIds {
        match self {
            Version::V0471 => v0471::ids(),
            Version::V0470 => v0470::ids(),
            Version::Rel004 => rel004::ids(),
            Version::Rel006 => rel006::ids(),
        }
    }

    pub fn build_join(&self, name: &[u8]) -> Result<Vec<u8>, String> {
        crate::protocols::build_join(*self, name)
    }

    pub fn parse_join(&self, data: &[u8]) -> Result<JoinInfo, String> {
        crate::protocols::parse_join(*self, data)
    }

    pub fn build_store_request(&self, files: &[StoreFile]) -> Vec<u8> {
        crate::protocols::build_store_request(*self, files)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct MsgIds {
    pub client_join: u8,
    pub join: u8,
    pub special_signal: u8,
    pub spawn_granted: u8,
    pub client_message: u8,
    pub player_text: u8,
    pub server_data: u8,
    pub request_class: u8,
    pub request_spawn: u8,
    pub spawn: u8,
    pub storefiles_needed: u8,
    pub connection_lost: u8,
    pub connection_attempt_failed: u8,
    pub no_free_incoming: u8,
    pub disconnection_notification: u8,
    pub connection_accepted: u8,
    pub new_incoming_connection: u8,
    pub invalid_password: u8,
    pub ip_recently_connected: u8,
    pub incompatible_protocol: u8,
    pub download_progress: u8,
    pub file_list_header: u8,
    pub file_list_file: u8,
    pub file_list_reference_push_ack: u8,
    pub file_list_reference_push: u8,
    pub snd_receipt_acked: u8,
    pub snd_receipt_loss: u8,
}

#[derive(Clone, Debug)]
pub struct StoreFile {
    pub name: Vec<u8>,
    pub sha1: [u8; 20],
    pub size: u32,
    pub has_size: bool,
}

#[derive(Clone, Debug, Default)]
pub struct JoinInfo {
    pub player_id: u8,
    pub bounds: [f32; 4],
    pub hostname: Vec<u8>,
    pub name: Vec<u8>,
    pub files: Vec<StoreFile>,
    pub store_url: Vec<u8>,
    pub has_store_url: bool,
}

pub fn build_join(version: Version, name: &[u8]) -> Result<Vec<u8>, String> {
    let mut bs = BitWriter::new();
    let ids = version.ids();
    if version.is_old_join() {
        if name.is_empty() || name.len() > 255 {
            return Err("name must be 1..255 bytes".to_string());
        }
        bs.write_u8(ids.client_join);
        let net = version.join_net_version();
        let mut hdr = vec![0x03, 0x0D, 0xC5, 0x32];
        hdr.extend_from_slice(&net.to_be_bytes());
        hdr.push(name.len() as u8);
        bs.write_aligned_bytes(&hdr);
        bs.write_aligned_bytes(name);
        bs.write_bit(false);
        let mut block = vec![0x94u8];
        block.extend(std::iter::repeat_n(0x18, 40));
        block.push(0xCA);
        block.extend(std::iter::repeat_n(0x0C, 40));
        let block_len = if net > 0x10747 { 91 } else { 83 };
        block.resize(block_len, 0);
        bs.write_aligned_bytes(&block);
    } else {
        if name.is_empty() || name.len() > 31 {
            return Err("name must be 1..31 bytes".to_string());
        }
        bs.write_u8(ids.client_join);
        let net = version.join_net_version();
        let build = version.join_build_version();
        bs.write_u32(net >> 1);
        bs.write_bit((net & 1) != 0);
        bs.write_u32(build >> 1);
        bs.write_bit((build & 1) != 0);
        encode_string(name, &mut bs);
        bs.write_u8(0xF0);
        bs.write_bit(true);
        encode_string(b"0000000000000000000000000000000000000001", &mut bs);
        bs.write_bit(true);
        encode_string(b"0000000000000000000000000000000000000000", &mut bs);
    }
    Ok(bs.into_bytes())
}

fn read_name(reader: &mut BitReader) -> Result<Vec<u8>, String> {
    let len = reader
        .read_aligned_bytes(1)
        .ok_or("truncated name length")?[0] as usize;
    reader
        .read_bytes(len)
        .ok_or_else(|| "truncated name".to_string())
}

pub fn parse_join(version: Version, data: &[u8]) -> Result<JoinInfo, String> {
    if data.len() < 8 {
        return Err("short JOIN packet".to_string());
    }
    let mut bs = BitReader::new(data);
    bs.read_u8().ok_or("JOIN: missing id")?;
    bs.read_bytes(3).ok_or("JOIN: truncated header")?;
    let player_id = bs.read_u8().ok_or("JOIN: unable to read player id")?;
    let mut bounds = [0f32; 4];
    for b in bounds.iter_mut() {
        *b = bs.read_f32().ok_or("JOIN: unable to read bounds")?;
    }
    let hostname = read_name(&mut bs).map_err(|e| format!("JOIN: {}", e))?;
    let name = read_name(&mut bs).map_err(|e| format!("JOIN: {}", e))?;
    let mut out = JoinInfo {
        player_id,
        bounds,
        hostname,
        name,
        files: Vec::new(),
        store_url: Vec::new(),
        has_store_url: false,
    };

    if matches!(version, Version::Rel004 | Version::Rel006) {
        let count = bs
            .read_aligned_bytes(1)
            .ok_or("JOIN: unable to read file count")?[0] as usize;
        out.files.reserve(count);
        for _ in 0..count {
            let sha1v = bs.read_bytes(20).ok_or("JOIN: truncated file hash")?;
            let mut sha1 = [0u8; 20];
            sha1.copy_from_slice(&sha1v);
            let name_len = bs
                .read_aligned_bytes(1)
                .ok_or("JOIN: truncated file name length")?[0] as usize;
            let fname = bs.read_bytes(name_len).ok_or("JOIN: truncated file name")?;
            out.files.push(StoreFile {
                name: fname,
                sha1,
                size: 0,
                has_size: false,
            });
        }
        return Ok(out);
    }

    if matches!(version, Version::V0470) {
        let count = bs.read_u16().ok_or("JOIN: unable to read file count")? as usize;
        out.files.reserve(count);
        for _ in 0..count {
            let sha1v = bs.read_bytes(20).ok_or("JOIN: truncated file hash")?;
            let mut sha1 = [0u8; 20];
            sha1.copy_from_slice(&sha1v);
            let size = bs.read_u32().ok_or("JOIN: truncated file size")?;
            let name_len = bs.read_u16().ok_or("JOIN: truncated file name length")? as usize;
            let fname = bs.read_bytes(name_len).ok_or("JOIN: truncated file name")?;
            let _ = bs.read_bit();
            out.files.push(StoreFile {
                name: fname,
                sha1,
                size,
                has_size: true,
            });
        }
        return Ok(out);
    }

    // 0.4.7.1 compressed store list.
    if bs
        .read_bit()
        .ok_or("JOIN: unable to read compressed-stream flag")?
    {
        return Err("JOIN: unexpected compressed-stream flag".to_string());
    }
    let source_len = bs.read_u32().ok_or("JOIN: unable to read source length")?;
    if bs
        .read_bit()
        .ok_or("JOIN: unable to read compressed-stream flag (2)")?
    {
        return Err("JOIN: unexpected compressed-stream flag (2)".to_string());
    }
    let comp_len = bs
        .read_u32()
        .ok_or("JOIN: unable to read compressed length")?;
    if source_len > 64 * 1024 * 1024 || comp_len > 64 * 1024 * 1024 {
        return Err("JOIN: store payload too large".to_string());
    }
    let compressed = bs
        .read_bytes(comp_len as usize)
        .ok_or("JOIN: truncated compressed payload")?;
    let mut decoder = flate2::read::ZlibDecoder::new(&compressed[..]);
    let mut plain = Vec::with_capacity(source_len as usize);
    decoder
        .read_to_end(&mut plain)
        .map_err(|_| "JOIN: zlib decompression failed".to_string())?;
    if plain.len() != source_len as usize {
        return Err("JOIN: zlib decompression failed".to_string());
    }
    let mut us = BitReader::new(&plain);
    let count = us.read_u16().ok_or("JOIN: unable to read file count")? as usize;
    out.files.reserve(count);
    for _ in 0..count {
        let sha1v = us.read_bytes(20).ok_or("JOIN: truncated file hash")?;
        let mut sha1 = [0u8; 20];
        sha1.copy_from_slice(&sha1v);
        let size = us.read_u32().ok_or("JOIN: truncated file size")?;
        let name_len = us.read_u16().ok_or("JOIN: truncated file name length")? as usize;
        let fname = us.read_bytes(name_len).ok_or("JOIN: truncated file name")?;
        let _ = us.read_bit();
        out.files.push(StoreFile {
            name: fname,
            sha1,
            size,
            has_size: true,
        });
    }
    let has_url = us.read_u8().ok_or("JOIN: unable to read store-url flag")?;
    out.has_store_url = has_url != 0;
    if out.has_store_url {
        let url_len = us
            .read_u16()
            .ok_or("JOIN: unable to read store-url length")? as usize;
        out.store_url = us.read_bytes(url_len).ok_or("JOIN: truncated store-url")?;
    }
    Ok(out)
}

// Builds the store request body for a batch (including the message id).
pub fn build_store_request(version: Version, files: &[StoreFile]) -> Vec<u8> {
    let mut bs = BitWriter::new();
    bs.write_u8(version.ids().storefiles_needed);
    if files.is_empty() {
        bs.write_u8(0);
        bs.write_u8(0);
        bs.write_u8(0);
        if !matches!(version, Version::Rel004 | Version::Rel006) {
            bs.write_u16(0);
        }
    } else {
        bs.write_u8(files.len() as u8);
        bs.write_u8(0);
        bs.write_u8(0);
        for f in files {
            bs.write_bytes(&f.sha1);
        }
    }
    bs.into_bytes()
}

// Parses server chat packet body after the message id.
pub fn parse_chat(data: &[u8]) -> Option<(u8, u8, u8, Vec<u8>)> {
    if data.len() < 10 {
        return None;
    }
    let rgb = [data[1], data[2], data[3]];
    let len = ((data[7] as usize) << 8) | data[8] as usize;
    let avail = data.len() - 9;
    let len = len.min(avail);
    Some((rgb[0], rgb[1], rgb[2], data[9..9 + len].to_vec()))
}

pub fn calc_byte(h: u8, t: u8, r: u8) -> u8 {
    (h.wrapping_mul(32))
        .wrapping_add(t.wrapping_mul(2))
        .wrapping_add(r >> 3)
}

// Parses server player-text packet into (player_id, raw text) using the VC bit packing.
pub fn parse_player_text(data: &[u8]) -> Option<(u8, Vec<u8>)> {
    let mut bs = BitReader::new(data);
    bs.read_u8()?;
    bs.read_bytes(3)?;
    let pid = bs.read_u8()?;
    bs.read_u8()?;
    let lb0 = bs.read_bits(12)? as u16;
    let lb0_bytes = lb0.to_be_bytes();
    let mut len = calc_byte(lb0_bytes[0] >> 4, lb0_bytes[0] & 15, lb0_bytes[1]) as u16;
    if len > 1024 {
        len = 1024;
    }
    let mut rem = lb0_bytes[1];
    let mut raw = Vec::with_capacity(len as usize);
    for _ in 0..len {
        let tmp = match bs.read_u8() {
            Some(v) => v,
            None => break,
        };
        raw.push(calc_byte(rem & 7, tmp >> 4, tmp & 15));
        rem = tmp;
    }
    Some((pid, raw))
}

pub fn parse_stream(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 5 {
        return None;
    }
    let len = u32::from_be_bytes([data[1], data[2], data[3], data[4]]) as usize;
    let avail = data.len() - 5;
    let len = len.min(avail);
    Some(data[5..5 + len].to_vec())
}
