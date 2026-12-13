use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

/// Find the profile directory for either supported Cargo output layout.
/// Restrict the search to larp's own build directory; a parent folder named
/// `build` elsewhere in a custom target path is not sufficient.
pub fn profile_dir(out: &Path) -> Option<&Path> {
    if out.file_name()?.to_str()? != "out" {
        return None;
    }
    let hash = out.parent()?;
    let parent = hash.parent()?;
    let build = if parent.file_name()?.to_str()? == "larp" {
        parent.parent()?
    } else if hash.file_name()?.to_str()?.strip_prefix("larp-").is_some_and(|s| !s.is_empty()) {
        parent
    } else {
        return None;
    };
    if build.file_name()?.to_str()? != "build" {
        return None;
    }
    build.parent().filter(|p| p.file_name().is_some())
}

/// Only update a folder created by this build. The loader scans regular
/// files, so keep temporary files inside the marker directory.
pub fn stage(dir: &Path, built: &[PathBuf]) -> io::Result<bool> {
    let marker = dir.join(".vodka-build");
    match fs::create_dir(dir) {
        Ok(()) => fs::create_dir(&marker)?,
        Err(e) if e.kind() == ErrorKind::AlreadyExists => {
            if !marker.is_dir() || dir.is_symlink() || marker.is_symlink() {
                return Ok(false);
            }
        }
        Err(e) => return Err(e),
    }
    for source in built {
        let name = source.file_name().unwrap();
        let dest = dir.join(name);
        let bytes = fs::read(source)?;
        if fs::read(&dest).is_ok_and(|current| current == bytes) {
            continue;
        }
        let part = marker.join(name);
        fs::write(&part, bytes)?;
        fs::rename(part, dest)?;
    }
    Ok(true)
}
