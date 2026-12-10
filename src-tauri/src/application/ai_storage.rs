//! Backend-only filesystem validation for the managed AI assets.
use std::{fs, fs::File, io::Write, path::{Path, PathBuf}};

use serde::Deserialize;

#[derive(Deserialize)]
struct RuntimeEntry {
    name: String,
    sha256: Option<String>,
    link: Option<String>,
}

#[cfg(windows)]
const RUNTIME_ENTRIES: &str = include_str!("../../resources/llama-b13043-windows.json");
#[cfg(target_os = "linux")]
const RUNTIME_ENTRIES: &str = include_str!("../../resources/llama-b13043-linux.json");
#[cfg(not(any(windows, target_os = "linux")))]
const RUNTIME_ENTRIES: &str = "[]";

pub(super) fn check_path(path: &Path) -> Result<(), String> {
    if !path.is_absolute() { return Err("Choose an absolute local path.".into()); }
    for component in path.components() {
        if matches!(component, std::path::Component::ParentDir) {
            return Err("Parent traversal is not permitted in managed storage.".into());
        }
    }
    for ancestor in path.ancestors().filter(|path| path.has_root()) {
        let metadata = match fs::symlink_metadata(ancestor) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error.to_string()),
        };
        #[cfg(windows)]
        if std::os::windows::fs::MetadataExt::file_attributes(&metadata) & 0x400 != 0 {
            return Err("Managed storage cannot cross a reparse point.".into());
        }
        if metadata.is_symlink() { return Err("Managed storage cannot cross a symbolic link.".into()); }
    }
    Ok(())
}

pub(super) fn prepare(root: &Path) -> Result<(), String> {
    for name in ["models", "runtime", "cache", "staging", "logs"] {
        let path = root.join(name);
        check_path(&path)?;
        fs::create_dir_all(path).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub(super) fn runtime_folder(path: &Path) -> PathBuf {
    if cfg!(target_os = "linux") { path.join("llama-b13043") } else { path.to_path_buf() }
}

pub(super) fn verified_server(path: &Path) -> Result<(PathBuf, u64), String> {
    let entries: Vec<RuntimeEntry> = serde_json::from_str(RUNTIME_ENTRIES).map_err(|e| e.to_string())?;
    if entries.is_empty() { return Err("No pinned runtime is available for this platform.".into()); }
    let folder = runtime_folder(path);
    check_path(&folder)?;
    let mut bytes = 0;
    for entry in fs::read_dir(&folder).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        if !entries.iter().any(|item| entry.file_name() == item.name.as_str())
            && !(cfg!(windows) && entry.file_name() == "fluffytarrot-runtime.sha256") {
            return Err("Unexpected file in installed runtime. Reinstall the pinned runtime.".into());
        }
    }
    for entry in entries {
        let file = folder.join(&entry.name);
        if let Some(link) = entry.link {
            // The pinned Linux archive supplies relative library aliases.
            if fs::read_link(&file).map_err(|e| e.to_string())? != Path::new(&link) {
                return Err(format!("Runtime library alias failed integrity checks: {}", entry.name));
            }
        } else {
            check_path(&file)?;
            let meta = fs::metadata(&file).map_err(|e| e.to_string())?;
            let expected = entry.sha256.ok_or("Missing runtime pin.")?;
            if !meta.is_file() || super::local_ai::hash_file(&file)? != expected {
                return Err(format!("Runtime file failed integrity verification: {}", entry.name));
            }
            bytes += meta.len();
        }
    }
    let file = if cfg!(windows) { "llama-server.exe" } else { "llama-server" };
    Ok((folder.join(file), bytes))
}

pub(super) fn copy_runtime(source: &Path, destination: &Path) -> Result<(), String> {
    let entries: Vec<RuntimeEntry> = serde_json::from_str(RUNTIME_ENTRIES).map_err(|e| e.to_string())?;
    let source = runtime_folder(source);
    let destination = runtime_folder(destination);
    fs::create_dir_all(&destination).map_err(|e| e.to_string())?;
    for entry in entries {
        let dest = destination.join(&entry.name);
        if let Some(link) = entry.link {
            #[cfg(unix)]
            std::os::unix::fs::symlink(link, dest).map_err(|e| e.to_string())?;
            #[cfg(not(unix))]
            return Err(format!("Unexpected runtime link: {link}"));
        } else {
            let source = source.join(&entry.name);
            check_path(&source)?;
            fs::copy(source, &dest).map_err(|e| e.to_string())?;
            File::options().write(true).open(dest).and_then(|f| f.sync_all()).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

pub(super) fn save_location(config: &Path, location: &impl serde::Serialize) -> Result<(), String> {
    check_path(config)?;
    let nonce = getrandom::u64().map_err(|e| e.to_string())?;
    let partial = config.with_extension(format!("{nonce}.tmp"));
    let mut file = File::options().write(true).create_new(true).open(&partial).map_err(|e| e.to_string())?;
    let bytes = serde_json::to_vec(location).map_err(|e| e.to_string())?;
    file.write_all(&bytes).and_then(|_| file.sync_all()).map_err(|e| e.to_string())?;
    drop(file);
    fs::rename(&partial, config).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn managed_paths_reject_parent_traversal() {
        assert!(check_path(&std::env::temp_dir().join("first").join("..").join("other")).is_err());
        assert!(check_path(Path::new("relative")).is_err());
    }
}
