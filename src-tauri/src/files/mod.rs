use crate::utils::{validate_safe_path, JarvisError};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;
use walkdir::WalkDir;

const MAX_SEARCH_RESULTS: usize = 50;
const CHUNK_SIZE: usize = 64 * 1024; // 64 KB streaming chunks to protect RAM budget
const MAX_READ_BYTES: usize = 256 * 1024; // 256 KB preview limit

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntry {
    pub name: String,
    pub path: String,
    pub size_bytes: u64,
    pub is_dir: bool,
}

pub fn search_approved_files(
    query: &str,
    extension: Option<&str>,
    approved_dirs: &[String],
) -> Result<Vec<FileEntry>, JarvisError> {
    if approved_dirs.is_empty() {
        return Err(JarvisError::PermissionDenied(
            "No approved directories configured".into(),
        ));
    }

    let q_lower = query.to_lowercase();
    let ext_lower = extension.map(|e| e.trim_start_matches('.').to_lowercase());
    let mut results = Vec::new();

    for dir in approved_dirs {
        let Ok(canon_dir) = fs::canonicalize(dir) else {
            continue;
        };
        for entry in WalkDir::new(&canon_dir)
            .max_depth(5)
            .follow_links(false)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if results.len() >= MAX_SEARCH_RESULTS {
                break;
            }
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            let name_lower = name.to_lowercase();

            if !q_lower.is_empty() && !name_lower.contains(&q_lower) {
                continue;
            }
            if let Some(ref ext) = ext_lower {
                let file_ext = path
                    .extension()
                    .and_then(|s| s.to_str())
                    .unwrap_or_default()
                    .to_lowercase();
                if &file_ext != ext {
                    continue;
                }
            }
            let size_bytes = entry.metadata().map(|m| m.len()).unwrap_or(0);
            results.push(FileEntry {
                name,
                path: path.to_string_lossy().to_string(),
                size_bytes,
                is_dir: entry.file_type().is_dir(),
            });
        }
    }

    Ok(results)
}

/// Reads a permitted text file in bounded 64 KB chunks without loading huge files into RAM.
pub fn read_file_bounded(raw_path: &str, approved_dirs: &[String]) -> Result<String, JarvisError> {
    let safe_path = validate_safe_path(raw_path, approved_dirs)?;
    let mut file = File::open(&safe_path)
        .map_err(|e| JarvisError::System(format!("Unable to open file: {e}")))?;

    let mut buffer = vec![0u8; CHUNK_SIZE];
    let mut collected = Vec::new();
    while collected.len() < MAX_READ_BYTES {
        let n = file
            .read(&mut buffer)
            .map_err(|e| JarvisError::System(format!("Read error: {e}")))?;
        if n == 0 {
            break;
        }
        collected.extend_from_slice(&buffer[..n]);
    }

    Ok(String::from_utf8_lossy(&collected).to_string())
}

/// Moves a file to the Windows Recycle Bin instead of permanent deletion.
pub fn delete_to_recycle_bin(raw_path: &str, approved_dirs: &[String]) -> Result<String, JarvisError> {
    let safe_path = validate_safe_path(raw_path, approved_dirs)?;
    trash::delete(&safe_path)
        .map_err(|e| JarvisError::System(format!("Recycle Bin move failed: {e}")))?;
    Ok(format!("Moved to Recycle Bin: {}", safe_path.display()))
}

pub fn create_folder_safe(raw_path: &str, approved_dirs: &[String]) -> Result<String, JarvisError> {
    let safe_path = validate_safe_path(raw_path, approved_dirs)?;
    fs::create_dir_all(&safe_path)
        .map_err(|e| JarvisError::System(format!("Create folder failed: {e}")))?;
    Ok(format!("Created folder: {}", safe_path.display()))
}

pub fn move_or_copy_safe(
    source: &str,
    destination: &str,
    approved_dirs: &[String],
    is_move: bool,
) -> Result<String, JarvisError> {
    let src = validate_safe_path(source, approved_dirs)?;
    let dst = validate_safe_path(destination, approved_dirs)?;
    if dst.exists() {
        return Err(JarvisError::Validation(
            "Destination already exists; refusing to overwrite without explicit authorization"
                .into(),
        ));
    }
    if is_move {
        fs::rename(&src, &dst)
            .map_err(|e| JarvisError::System(format!("Move failed: {e}")))?;
        Ok(format!("Moved {} -> {}", src.display(), dst.display()))
    } else {
        fs::copy(&src, &dst)
            .map_err(|e| JarvisError::System(format!("Copy failed: {e}")))?;
        Ok(format!("Copied {} -> {}", src.display(), dst.display()))
    }
}

pub fn rename_safe(
    raw_path: &str,
    new_name: &str,
    approved_dirs: &[String],
) -> Result<String, JarvisError> {
    let src = validate_safe_path(raw_path, approved_dirs)?;
    let parent = src
        .parent()
        .ok_or_else(|| JarvisError::Validation("Missing parent directory".into()))?;
    let dst = parent.join(new_name);
    if dst.exists() {
        return Err(JarvisError::Validation(
            "Target filename already exists".into(),
        ));
    }
    fs::rename(&src, &dst).map_err(|e| JarvisError::System(format!("Rename failed: {e}")))?;
    Ok(format!("Renamed to {}", dst.display()))
}

pub fn find_duplicate_files(
    dir: &str,
    approved_dirs: &[String],
) -> Result<Vec<Vec<String>>, JarvisError> {
    let safe_dir = validate_safe_path(dir, approved_dirs)?;
    let mut size_groups: HashMap<u64, Vec<String>> = HashMap::new();

    for entry in WalkDir::new(&safe_dir)
        .max_depth(4)
        .follow_links(false)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        if entry.file_type().is_file() {
            if let Ok(meta) = entry.metadata() {
                if meta.len() > 0 && meta.len() < 50 * 1024 * 1024 {
                    size_groups
                        .entry(meta.len())
                        .or_default()
                        .push(entry.path().to_string_lossy().to_string());
                }
            }
        }
    }

    let mut hash_groups: HashMap<String, Vec<String>> = HashMap::new();
    for (_, paths) in size_groups.into_iter().filter(|(_, v)| v.len() > 1) {
        for p in paths {
            if let Ok(hash) = hash_file_chunked(Path::new(&p)) {
                hash_groups.entry(hash).or_default().push(p);
            }
        }
    }

    Ok(hash_groups
        .into_values()
        .filter(|g| g.len() > 1)
        .take(25)
        .collect())
}

fn hash_file_chunked(path: &Path) -> std::io::Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; CHUNK_SIZE];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}
