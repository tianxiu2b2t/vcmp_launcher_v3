// Receive side of SLikeNet's FileListTransfer plugin.
use crate::stream::bitstream::BitReader;
use crate::stream::string_codec::decode_string;
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub struct ReceivedFile {
    pub name: Vec<u8>,
    pub data: Vec<u8>,
}

#[derive(Clone, Debug)]
pub struct FileHeaderInfo {
    pub name: Vec<u8>,
    pub file_len: u64,
    pub header_bytes: u64,
}

#[derive(Clone, Debug)]
pub struct ReferencePushResult {
    pub set_id: u16,
    pub completed: Option<ReceivedFile>,
    // (filename, bytes_done, bytes_total)
    pub progress: Option<(Vec<u8>, u64, u64)>,
}

// Parses just the FileListTransfer file header (available at the start of the
// first split fragment), without waiting for the whole file.
pub fn peek_file_header(data: &[u8]) -> Option<FileHeaderInfo> {
    let mut br = BitReader::new(data);
    br.read_u8()?;
    br.read_u8()?;
    br.read_u32()?;
    br.read_u32()?;
    br.read_u32()?;
    br.read_u16()?;
    let name = decode_string(&mut br, 512)?;
    let _file_index = br.read_compressed_u32()?;
    let file_len = br.read_compressed_u32()? as u64;
    br.align_read();
    let header_bytes = br.bit_pos().div_ceil(8) as u64;
    Some(FileHeaderInfo {
        name,
        file_len,
        header_bytes,
    })
}

pub struct FileListReceiver {
    active: bool,
    set_id: u16,
    expected_count: u32,
    received_files: u32,
    got_header: bool,
    pushed: BTreeMap<u32, Vec<u8>>,
    pub done: bool,
}

impl FileListReceiver {
    pub fn new() -> Self {
        Self {
            active: false,
            set_id: 0,
            expected_count: 0,
            received_files: 0,
            got_header: false,
            pushed: BTreeMap::new(),
            done: false,
        }
    }

    pub fn start_batch(&mut self) {
        self.active = true;
        self.got_header = false;
        self.expected_count = 0;
        self.received_files = 0;
        self.pushed.clear();
        self.done = false;
    }

    pub fn set_id(&self) -> u16 {
        self.set_id
    }

    pub fn expected_count(&self) -> u32 {
        self.expected_count
    }

    // Returns true when the set is considered complete.
    pub fn handle_header(&mut self, data: &[u8]) -> bool {
        let mut br = BitReader::new(data);
        if br.read_u8().is_none() {
            return self.done;
        }
        let set_id = match br.read_u16() {
            Some(v) => v,
            None => return self.done,
        };
        let anything = match br.read_bit() {
            Some(v) => v,
            None => return self.done,
        };
        self.set_id = set_id;
        self.active = true;
        if anything {
            let count = match br.read_compressed_u32() {
                Some(v) => v,
                None => return self.done,
            };
            let _total_len = match br.read_compressed_u32() {
                Some(v) => v,
                None => return self.done,
            };
            self.expected_count = count;
            self.received_files = 0;
            self.got_header = true;
            self.done = count == 0;
        } else {
            self.done = true;
        }
        self.done
    }

    fn mark_file_done(&mut self) {
        self.received_files = self.received_files.saturating_add(1);
        if self.expected_count > 0 && self.received_files >= self.expected_count {
            self.done = true;
        }
    }

    pub fn handle_file(&mut self, data: &[u8]) -> Option<ReceivedFile> {
        let mut br = BitReader::new(data);
        br.read_u8()?;
        // FileListNodeContext: op (u8) + three u32 big-endian fields.
        br.read_u8()?;
        br.read_u32()?;
        br.read_u32()?;
        br.read_u32()?;
        let _set_id = br.read_u16()?;
        let name = decode_string(&mut br, 512)?;
        let _file_index = br.read_compressed_u32()?;
        let file_len = br.read_compressed_u32()? as usize;
        br.align_read();
        if file_len > 512 * 1024 * 1024 {
            return None;
        }
        let data_bytes = br.read_bytes(file_len)?;
        self.mark_file_done();
        Some(ReceivedFile {
            name,
            data: data_bytes,
        })
    }

    // Incremental reference push used by FileListTransfer when the server
    // streams a large file in chunks.
    pub fn handle_reference_push(&mut self, data: &[u8]) -> Option<ReferencePushResult> {
        let mut br = BitReader::new(data);
        br.read_u8()?;
        // FileListNodeContext
        br.read_u8()?;
        br.read_u32()?;
        br.read_u32()?;
        br.read_u32()?;
        let set_id = br.read_u16()?;
        let name = decode_string(&mut br, 512)?;
        let file_index = br.read_compressed_u32()?;
        let total_len = br.read_compressed_u32()? as usize;
        let offset = br.read_compressed_u32()? as usize;
        let chunk_len = br.read_compressed_u32()? as usize;
        let last_chunk = br.read_bit()?;
        if total_len > 512 * 1024 * 1024 {
            return Some(ReferencePushResult {
                set_id,
                completed: None,
                progress: None,
            });
        }
        br.align_read();
        let chunk = match br.read_bytes(chunk_len) {
            Some(c) => c,
            None => {
                return Some(ReferencePushResult {
                    set_id,
                    completed: None,
                    progress: None,
                });
            }
        };
        if offset.saturating_add(chunk_len) > total_len {
            return Some(ReferencePushResult {
                set_id,
                completed: None,
                progress: None,
            });
        }
        let entry = self
            .pushed
            .entry(file_index)
            .or_insert_with(|| vec![0u8; total_len]);
        if entry.len() != total_len {
            entry.resize(total_len, 0);
        }
        entry[offset..offset + chunk_len].copy_from_slice(&chunk);
        let progress = Some((name.clone(), (offset + chunk_len) as u64, total_len as u64));
        if last_chunk {
            let file_data = self.pushed.remove(&file_index).unwrap_or_default();
            self.mark_file_done();
            Some(ReferencePushResult {
                set_id,
                completed: Some(ReceivedFile {
                    name,
                    data: file_data,
                }),
                progress,
            })
        } else {
            Some(ReferencePushResult {
                set_id,
                completed: None,
                progress,
            })
        }
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn got_header(&self) -> bool {
        self.got_header
    }
}

impl Default for FileListReceiver {
    fn default() -> Self {
        Self::new()
    }
}
