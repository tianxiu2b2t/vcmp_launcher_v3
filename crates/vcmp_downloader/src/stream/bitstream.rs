// RakNet BitStream-compatible bit-level reader/writer.
// On little-endian hosts RakNet's BitStream writes multi-byte integers and floats
// in network (big-endian) order. Bits are stored MSB-first in each byte.

pub struct BitWriter {
    data: Vec<u8>,
    bit_len: usize,
}

impl BitWriter {
    pub fn new() -> Self {
        Self {
            data: Vec::new(),
            bit_len: 0,
        }
    }

    pub fn bit_len(&self) -> usize {
        self.bit_len
    }

    pub fn write_bit(&mut self, bit: bool) {
        let byte_pos = self.bit_len >> 3;
        if byte_pos >= self.data.len() {
            self.data.push(0);
        }
        if bit {
            let shift = 7 - (self.bit_len & 7);
            self.data[byte_pos] |= 1u8 << shift;
        }
        self.bit_len += 1;
    }

    // Writes the low bits bits of value, most-significant bit first.
    pub fn write_bits(&mut self, value: u64, bits: usize) {
        if bits == 0 {
            return;
        }
        let mut i = bits;
        while i > 0 {
            i -= 1;
            self.write_bit(((value >> i) & 1) != 0);
        }
    }

    pub fn write_u8(&mut self, value: u8) {
        self.write_bits(value as u64, 8);
    }

    pub fn write_u16(&mut self, value: u16) {
        self.write_bits(value as u64, 16);
    }

    pub fn write_u32(&mut self, value: u32) {
        self.write_bits(value as u64, 32);
    }

    pub fn write_u64(&mut self, value: u64) {
        self.write_bits(value, 64);
    }

    pub fn write_f32(&mut self, value: f32) {
        self.write_u32(value.to_bits());
    }

    pub fn write_bytes(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.write_bits(b as u64, 8);
        }
    }

    pub fn align_write(&mut self) {
        let rem = self.bit_len & 7;
        if rem != 0 {
            let pad = 8 - rem;
            self.write_bits(0, pad);
        }
    }

    pub fn write_aligned_bytes(&mut self, bytes: &[u8]) {
        self.align_write();
        self.write_bytes(bytes);
    }

    // BitStream::WriteCompressed(unsigned int) - a bit-level integer compression.
    pub fn write_compressed_u32(&mut self, value: u32) {
        // Typed WriteCompressed first byte-swaps to network order.
        let bytes = value.to_be_bytes();
        let mut current: isize = 3;
        while current > 0 {
            let idx = current as usize;
            if bytes[idx] == 0 {
                self.write_bit(true);
            } else {
                self.write_bit(false);
                for &b in &bytes[..=idx] {
                    self.write_u8(b);
                }
                return;
            }
            current -= 1;
        }
        if (bytes[0] & 0xF0) == 0 {
            self.write_bit(true);
            self.write_bits((bytes[0] & 0x0F) as u64, 4);
        } else {
            self.write_bit(false);
            self.write_u8(bytes[0]);
        }
    }

    pub fn bytes(&self) -> &[u8] {
        &self.data[..self.bit_len.div_ceil(8)]
    }

    pub fn into_bytes(mut self) -> Vec<u8> {
        self.data.truncate(self.bit_len.div_ceil(8));
        self.data
    }

    pub fn write_bit_from(&mut self, data: &[u8], bit_index: usize) {
        let b = data.get(bit_index >> 3).copied().unwrap_or(0);
        self.write_bit(((b >> (7 - (bit_index & 7))) & 1) != 0);
    }
}

impl Default for BitWriter {
    fn default() -> Self {
        Self::new()
    }
}

pub struct BitReader<'a> {
    data: &'a [u8],
    bit_pos: usize,
    bit_end: usize,
}

impl<'a> BitReader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            bit_pos: 0,
            bit_end: data.len() * 8,
        }
    }

    pub fn with_bit_len(data: &'a [u8], bit_len: usize) -> Self {
        Self {
            data,
            bit_pos: 0,
            bit_end: bit_len.min(data.len() * 8),
        }
    }

    pub fn bit_pos(&self) -> usize {
        self.bit_pos
    }

    pub fn remaining_bits(&self) -> usize {
        self.bit_end.saturating_sub(self.bit_pos)
    }

    pub fn read_bit(&mut self) -> Option<bool> {
        if self.bit_pos >= self.bit_end {
            return None;
        }
        let byte = self.data[self.bit_pos >> 3];
        let bit = ((byte >> (7 - (self.bit_pos & 7))) & 1) != 0;
        self.bit_pos += 1;
        Some(bit)
    }

    pub fn read_bits(&mut self, bits: usize) -> Option<u64> {
        if bits > 64 || self.remaining_bits() < bits {
            return None;
        }
        let mut value = 0u64;
        for _ in 0..bits {
            value = (value << 1) | (self.read_bit()? as u64);
        }
        Some(value)
    }

    pub fn read_u8(&mut self) -> Option<u8> {
        self.read_bits(8).map(|v| v as u8)
    }

    pub fn read_u16(&mut self) -> Option<u16> {
        self.read_bits(16).map(|v| v as u16)
    }

    pub fn read_u32(&mut self) -> Option<u32> {
        self.read_bits(32).map(|v| v as u32)
    }

    pub fn read_u64(&mut self) -> Option<u64> {
        self.read_bits(64)
    }

    pub fn read_f32(&mut self) -> Option<f32> {
        self.read_u32().map(f32::from_bits)
    }

    pub fn read_bytes(&mut self, count: usize) -> Option<Vec<u8>> {
        if self.remaining_bits() < count.saturating_mul(8) {
            return None;
        }
        let mut out = Vec::with_capacity(count);
        for _ in 0..count {
            out.push(self.read_u8()?);
        }
        Some(out)
    }

    pub fn align_read(&mut self) {
        let rem = self.bit_pos & 7;
        if rem != 0 {
            self.bit_pos += 8 - rem;
            if self.bit_pos > self.bit_end {
                self.bit_pos = self.bit_end;
            }
        }
    }

    pub fn read_aligned_bytes(&mut self, count: usize) -> Option<Vec<u8>> {
        self.align_read();
        self.read_bytes(count)
    }

    pub fn read_compressed_u32(&mut self) -> Option<u32> {
        let mut bytes = [0u8; 4];
        let mut current: isize = 3;
        while current > 0 {
            let idx = current as usize;
            let bit = self.read_bit()?;
            if bit {
                bytes[idx] = 0;
                current -= 1;
            } else {
                for b in bytes.iter_mut().take(idx + 1) {
                    *b = self.read_u8()?;
                }
                return Some(u32::from_be_bytes(bytes));
            }
        }
        let bit = self.read_bit()?;
        if bit {
            let low = self.read_bits(4)? as u8;
            bytes[0] = low;
        } else {
            bytes[0] = self.read_u8()?;
        }
        Some(u32::from_be_bytes(bytes))
    }

    pub fn read_bit_data(&mut self, bit_count: usize) -> Option<Vec<u8>> {
        let mut out = vec![0u8; bit_count.div_ceil(8)];
        for i in 0..bit_count {
            if self.read_bit()? {
                out[i >> 3] |= 1 << (7 - (i & 7));
            }
        }
        Some(out)
    }
}

pub fn hex_encode(data: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(data.len() * 2);
    for &b in data {
        out.push(DIGITS[(b >> 4) as usize] as char);
        out.push(DIGITS[(b & 15) as usize] as char);
    }
    out
}
