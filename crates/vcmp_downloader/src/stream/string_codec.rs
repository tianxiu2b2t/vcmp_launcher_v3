// Port of SLikeNet's StringCompressor / fixed-frequency Huffman tree (language 0).
use crate::stream::bitstream::{BitReader, BitWriter};

pub const ENGLISH_CHARACTER_FREQUENCIES: [u32; 256] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 722, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 11084, 58, 63, 1, 0, 31, 0, 317, 64, 64, 44, 0, 695, 62, 980, 266, 69, 67, 56, 7, 73, 3, 14,
    2, 69, 1, 167, 9, 1, 2, 25, 94, 0, 195, 139, 34, 96, 48, 103, 56, 125, 653, 21, 5, 23, 64, 85,
    44, 34, 7, 92, 76, 147, 12, 14, 57, 15, 39, 15, 1, 1, 1, 2, 3, 0, 3611, 845, 1077, 1884, 5870,
    841, 1057, 2501, 3212, 164, 531, 2019, 1330, 3056, 4037, 848, 47, 2586, 2919, 4771, 1707, 535,
    1106, 152, 1243, 100, 0, 2, 0, 10, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];

struct Node {
    left: Option<usize>,
    right: Option<usize>,
    parent: Option<usize>,
    value: u8,
    weight: u32,
}

pub struct HuffmanTree {
    nodes: Vec<Node>,
    leaves: [usize; 256],
    root: usize,
}

fn insert_sorted(list: &mut Vec<usize>, nodes: &[Node], idx: usize) {
    let weight = nodes[idx].weight;
    let mut pos = list.len();
    for (i, &n) in list.iter().enumerate() {
        if nodes[n].weight >= weight {
            pos = i;
            break;
        }
    }
    list.insert(pos, idx);
}

impl HuffmanTree {
    pub fn new(frequencies: &[u32; 256]) -> Self {
        let mut nodes: Vec<Node> = Vec::with_capacity(512);
        let mut leaves = [0usize; 256];
        let mut list: Vec<usize> = Vec::with_capacity(512);
        for (counter, &freq) in frequencies.iter().enumerate() {
            let idx = nodes.len();
            nodes.push(Node {
                left: None,
                right: None,
                parent: None,
                value: counter as u8,
                weight: if freq == 0 { 1 } else { freq },
            });
            leaves[counter] = idx;
            insert_sorted(&mut list, &nodes, idx);
        }
        while list.len() > 1 {
            let lesser = list.remove(0);
            let greater = list.remove(0);
            let idx = nodes.len();
            let weight = nodes[lesser].weight + nodes[greater].weight;
            nodes.push(Node {
                left: Some(lesser),
                right: Some(greater),
                parent: None,
                value: 0,
                weight,
            });
            nodes[lesser].parent = Some(idx);
            nodes[greater].parent = Some(idx);
            insert_sorted(&mut list, &nodes, idx);
        }
        let root = list[0];
        Self {
            nodes,
            leaves,
            root,
        }
    }

    pub fn default_tree() -> Self {
        Self::new(&ENGLISH_CHARACTER_FREQUENCIES)
    }

    fn encode_char(&self, value: u8, out: &mut BitWriter) {
        let mut idx = self.leaves[value as usize];
        let mut bits: Vec<bool> = Vec::new();
        while idx != self.root {
            let parent = match self.nodes[idx].parent {
                Some(p) => p,
                None => break,
            };
            if self.nodes[parent].left == Some(idx) {
                bits.push(false);
            } else {
                bits.push(true);
            }
            idx = parent;
        }
        for bit in bits.iter().rev() {
            out.write_bit(*bit);
        }
    }

    pub fn encode_array(&self, input: &[u8], out: &mut BitWriter) {
        for &b in input {
            self.encode_char(b, out);
        }
    }

    pub fn decode_array(
        &self,
        reader: &mut BitReader,
        bit_len: usize,
        max_chars: usize,
    ) -> Vec<u8> {
        let mut out = Vec::new();
        let mut current = self.root;
        let mut consumed = 0usize;
        while consumed < bit_len {
            let bit = match reader.read_bit() {
                Some(b) => b,
                None => break,
            };
            consumed += 1;
            current = if bit {
                match self.nodes[current].right {
                    Some(n) => n,
                    None => break,
                }
            } else {
                match self.nodes[current].left {
                    Some(n) => n,
                    None => break,
                }
            };
            if self.nodes[current].left.is_none() && self.nodes[current].right.is_none() {
                if out.len() < max_chars {
                    out.push(self.nodes[current].value);
                }
                current = self.root;
            }
        }
        // C++ DecodeString produces a NUL-terminated C string.
        if let Some(pos) = out.iter().position(|&b| b == 0) {
            out.truncate(pos);
        }
        out
    }
}

pub fn encode_string(input: &[u8], out: &mut BitWriter) {
    let tree = HuffmanTree::default_tree();
    let mut encoded = BitWriter::new();
    tree.encode_array(input, &mut encoded);
    let bit_length = encoded.bit_len() as u32;
    out.write_compressed_u32(bit_length);
    let data = encoded.bytes();
    let nbits = bit_length as usize;
    for i in 0..nbits {
        out.write_bit_from(data, i);
    }
}

pub fn encode_string_value(input: &[u8]) -> BitWriter {
    let mut out = BitWriter::new();
    encode_string(input, &mut out);
    out
}

pub fn decode_string(reader: &mut BitReader, max_chars: usize) -> Option<Vec<u8>> {
    let tree = HuffmanTree::default_tree();
    let bit_length = reader.read_compressed_u32()? as usize;
    if reader.remaining_bits() < bit_length {
        return None;
    }
    Some(tree.decode_array(reader, bit_length, max_chars))
}
