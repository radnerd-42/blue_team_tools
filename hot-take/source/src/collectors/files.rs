//! Collects file metadata (type via magic bytes, permissions, timestamps,
//! SHA-256 hash) and formats it for human-readable or JSON output.
//! For comments, questions, critiques, or issues, refer to https://github.com/radnerd-42

use itertools::Itertools;
use sha2::{Digest, Sha256};
use std::fs;
use std::fs::File;
use std::io;
use std::io::Read;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use thiserror::Error;
use crate::output;

/// Formats a byte slice as space-separated lowercase hex.
fn hex_spaced(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).join(" ")
}

/// Converts a `SystemTime` to a human-readable UTC string (`YYYY-MM-DD HH:MM:SS`).
#[derive(Debug, Error)]
enum TimeIssues {
    #[error("Corrupted timestamp: {0}")]
    CorruptedTime(String),
    #[error("timestamp before UNIX epoch")]
    BeforeEpoch,
}

fn fmt_utc(t: std::time::SystemTime) -> Result<String, TimeIssues> {
    let dur = t.duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| TimeIssues::BeforeEpoch)?;

    chrono::DateTime::from_timestamp(dur.as_secs() as i64, dur.subsec_nanos())
        .map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string())
        .ok_or_else(|| TimeIssues::CorruptedTime(format!("secs={}", dur.as_secs())))
}

/// Recursively collects all file and directory paths under `dir`.
pub fn walkdir(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut subs: Vec<PathBuf> = Vec::new();
    if dir.is_dir() {
        let _rd = match fs::read_dir(dir) {
            Ok(rd) => rd,
            Err(_) => return Ok(subs), // can't read this dir, move on
        };
        for entry in fs::read_dir(dir)? {
            let entry = match entry {
                Ok(e) => e,
                Err(_) => continue
            };
            let path = entry.path();
            subs.push(path.clone());
            if path.symlink_metadata()?.file_type().is_dir() {
                subs.extend(walkdir(&path)?);
            }
        }
    }
    Ok(subs)
}

/// Computes the SHA-256 hash of a file. Returns `"Directory"` if the path is a directory.
pub fn hash_file(path: &Path) -> io::Result<String> {
    if path.is_symlink() {
        return Ok("Symlink".to_string());
    } else if path.is_dir() {
        return Ok("Directory".to_string());
    } else if path.is_empty() {
        return Ok("Empty".to_string());
    } else if path.is_empty() {
        return Ok("Empty".to_string());
    }
    let mut file = File::open(path)?;
    let mut hash = Sha256::new();
    io::copy(&mut file, &mut hash)?;
    Ok(format!("{:x}", hash.finalize()))
}

/// Reads the first 32 bytes of a file and returns them as space-separated hex.
/// Returns `"Directory"` if the path is a directory.
pub fn magic_beans(path: &Path) -> io::Result<String> {
    if path.is_symlink() {
        return Ok("Symlink".to_string());
    } else if path.is_dir() {
        return Ok("Directory".to_string());
    } else if path.is_empty() {
        return Ok("Empty".to_string());
    } else if path.is_empty() {
        return Ok("Empty".to_string());
    }
    let file = File::open(path)?;
    let mut buffer = Vec::new();
    file.take(32).read_to_end(&mut buffer)?;
    Ok(hex_spaced(&buffer))
}

/// Gathers all metadata for a single file into a [`output::FileTri`] struct.
pub fn file_triage(file_path: &Path) -> std::io::Result<output::FileTri> {
    let meta = fs::metadata(file_path)?;
    Ok(output::FileTri {
        file: file_path.display().to_string(),
        size: meta.len(),
        permissions: format!("{:03o}", meta.permissions().mode() & 0o7777),
        cr_time: fmt_utc(meta.created()?).unwrap_or_else(|e| format!("{e}")),
        acc_time: fmt_utc(meta.accessed()?).unwrap_or_else(|e| format!("{e}")),
        mod_time: fmt_utc(meta.modified()?).unwrap_or_else(|e| format!("{e}")),
        file_hash: hash_file(file_path)?,
        magic_bytes: magic_beans(file_path)?,
    })
}   
