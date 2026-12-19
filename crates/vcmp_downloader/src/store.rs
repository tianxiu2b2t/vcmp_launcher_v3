use crate::protocols::StoreFile;
use sha1::{Digest, Sha1};
use std::fs::File;
use std::io::Read;
use std::path::PathBuf;

pub fn sha1_of_bytes(data: &[u8]) -> [u8; 20] {
    let mut hasher = Sha1::new();
    hasher.update(data);
    let out = hasher.finalize();
    let mut digest = [0u8; 20];
    digest.copy_from_slice(&out);
    digest
}

pub fn sha1_of_file(path: &std::path::Path) -> Option<([u8; 20], u64)> {
    let mut f = File::open(path).ok()?;
    let mut hasher = Sha1::new();
    let mut buf = [0u8; 65536];
    let mut total = 0u64;
    loop {
        let n = f.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        total += n as u64;
    }
    let out = hasher.finalize();
    let mut digest = [0u8; 20];
    digest.copy_from_slice(&out);
    Some((digest, total))
}

pub fn equal_sha1(a: &[u8; 20], b: &[u8; 20]) -> bool {
    a == b
}

// Rejects absolute paths, drive letters and ".." components.
pub fn normalize_rel(input: &[u8]) -> Option<Vec<u8>> {
    if input.is_empty() || input.contains(&0) {
        return None;
    }
    let mut s = input.to_vec();
    for b in s.iter_mut() {
        if *b == b'\\' {
            *b = b'/';
        }
    }
    if s[0] == b'/' {
        return None;
    }
    if s.len() >= 2 && s[1] == b':' {
        return None;
    }
    let mut result: Vec<u8> = Vec::new();
    let mut start = 0usize;
    loop {
        let pos = s[start..]
            .iter()
            .position(|&b| b == b'/')
            .map(|p| start + p);
        let end = pos.unwrap_or(s.len());
        let seg = &s[start..end];
        if !seg.is_empty() && seg != b"." {
            if seg == b".." {
                return None;
            }
            if !result.is_empty() {
                result.push(b'/');
            }
            result.extend_from_slice(seg);
        }
        match pos {
            Some(p) => start = p + 1,
            None => break,
        }
    }
    if result.is_empty() {
        return None;
    }
    Some(result)
}

pub fn glob_match(pattern: &[u8], text: &[u8]) -> bool {
    let mut pi = 0usize;
    let mut ti = 0usize;
    let mut star: Option<usize> = None;
    let mut match_pos = 0usize;
    while ti < text.len() {
        if pi < pattern.len() && (pattern[pi] == b'?' || pattern[pi] == text[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < pattern.len() && pattern[pi] == b'*' {
            star = Some(pi);
            pi += 1;
            match_pos = ti;
        } else if let Some(sp) = star {
            pi = sp + 1;
            match_pos += 1;
            ti = match_pos;
        } else {
            return false;
        }
    }
    while pi < pattern.len() && pattern[pi] == b'*' {
        pi += 1;
    }
    pi == pattern.len()
}

#[cfg(unix)]
pub fn rel_to_path(rel: &[u8]) -> PathBuf {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    PathBuf::from(OsStr::from_bytes(rel))
}

#[cfg(not(unix))]
pub fn rel_to_path(rel: &[u8]) -> PathBuf {
    PathBuf::from(String::from_utf8_lossy(rel).into_owned())
}

pub fn local_matches(out_dir: &str, f: &StoreFile) -> bool {
    let path = PathBuf::from(out_dir).join(rel_to_path(&f.name));
    if !path.is_file() {
        return false;
    }
    match sha1_of_file(&path) {
        Some((digest, size)) => digest == f.sha1 && (!f.has_size || size == f.size as u64),
        None => false,
    }
}
