//! The sensor helper with its libraries and the licence texts, carried inside the EXE (the
//! portable ZIP holds nothing else) and put into a folder at the first start of a version.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

// FILES: (name with '/', content), empty in a build without GIMBO_STATS_SENSORS; ID: version and hash
include!(concat!(env!("OUT_DIR"), "/pack.rs"));

pub const HELPER: &str = "GimboStats.Sensors.exe";
/// In `sensors`, written last: the pack that was put there completely.
const STAMP: &str = "pack.id";

/// The folder with `sensors` and the licence texts, brought up to this version on the first call.
///
/// An installed copy, and any with administrator rights, has them beside the program: what an
/// elevated process loads lies no less safe than the program itself. A portable copy keeps them
/// in the user's profile, unless an older version left its `sensors` beside it.
pub fn base() -> Option<&'static Path> {
    static BASE: OnceLock<Option<PathBuf>> = OnceLock::new();
    BASE.get_or_init(|| {
        let here = std::env::current_exe().ok()?.parent()?.to_path_buf();
        if FILES.is_empty() {
            return Some(here);
        }
        let installed = crate::install::installed_here();
        let there = here.join("sensors").join(HELPER).is_file();
        for (dir, own) in places(here, profile_dir(), installed, crate::admin::is_elevated(), there) {
            if complete(FILES, ID, &dir) {
                return Some(dir);
            }
            match put(FILES, ID, &dir, own, true) {
                Ok(_) => {
                    crate::log!("sensor helper: {ID} put into {}", dir.display());
                    return Some(dir);
                }
                Err(e) => crate::log!("sensor helper: not put into {}: {e}", dir.display()),
            }
        }
        None
    })
    .as_deref()
}

/// Where a portable copy keeps the files (`GIMBO_STATS_HOME`: with the settings).
pub fn profile_dir() -> Option<PathBuf> {
    match std::env::var_os("GIMBO_STATS_HOME") {
        Some(home) => Some(PathBuf::from(home)),
        None => std::env::var_os("LOCALAPPDATA").map(|l| PathBuf::from(l).join("GimboStats")),
    }
}

/// The folders to try in turn, each with "all files in it are ours".
fn places(here: PathBuf, profile: Option<PathBuf>, installed: bool, elevated: bool, there: bool) -> Vec<(PathBuf, bool)> {
    let beside = (installed || elevated || there).then_some((here, installed));
    // (the profile is open to every program of the user: nothing an elevated copy may run)
    let profile = profile.filter(|_| !elevated).map(|p| (p, true));
    beside.into_iter().chain(profile).collect()
}

fn complete(files: &[(&str, &[u8])], id: &str, dir: &Path) -> bool {
    std::fs::read_to_string(dir.join("sensors").join(STAMP)).is_ok_and(|s| s == id)
        // (a virus scanner may have taken one away)
        && files.iter().filter(|(n, _)| n.starts_with("sensors/")).all(|(n, _)| dir.join(n).is_file())
}

/// The files of this EXE into the folder of an installation; their size.
pub fn install_into(dir: &Path, keep_newer: bool) -> std::io::Result<u64> {
    if FILES.is_empty() {
        return Ok(0);
    }
    put(FILES, ID, dir, true, keep_newer)
}

/// `own`: false beside a portable copy, where a LICENSE.txt may be someone else's. `keep_newer`:
/// a sensor library its own update made newer stays.
fn put(files: &[(&str, &[u8])], id: &str, dir: &Path, own: bool, keep_newer: bool) -> std::io::Result<u64> {
    let sensors = dir.join("sensors");
    if crate::admin::is_elevated() {
        // a junction in a folder of the user would lead an elevated copy to other programs' files
        if let Some(l) = ["sensors", "licenses"].iter().find_map(|d| crate::install::link_within(dir, &dir.join(d))) {
            return Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, l.display().to_string()));
        }
    }
    std::fs::create_dir_all(&sensors)?;
    let stamp = sensors.join(STAMP);
    if stamp.exists() {
        std::fs::remove_file(&stamp)?;
    }
    // an unfinished library update is replaced whole: its backup would later put old files back
    let unfinished = crate::lhm::unfinished_backup(&sensors);
    let (mut size, mut kept) = (0, false);
    for (name, data) in files {
        let to = dir.join(name);
        size += data.len() as u64;
        let there = to.is_file();
        if there && ((!own && !name.contains('/')) || std::fs::read(&to).is_ok_and(|d| d == *data)) {
            continue;
        }
        if let Some(parent) = to.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let new = dir.join(format!("{name}.new"));
        write_through(&new, data)?;
        if there && keep_newer && !unfinished && name.ends_with(".dll") && crate::lhm::file_version(&to) > crate::lhm::file_version(&new) {
            kept = true;
            std::fs::remove_file(&new)?;
            continue;
        }
        match crate::update::replace(&new, &to) {
            // (one still in use goes with the next start's cleanup)
            Ok(old) => drop(old.map(std::fs::remove_file)),
            Err(e) => {
                let _ = std::fs::remove_file(&new);
                return Err(e);
            }
        }
    }
    if unfinished {
        std::fs::remove_dir_all(sensors.join(crate::lhm::BACKUP))?;
    }
    if kept {
        crate::install::keep_library_config(&sensors);
    }
    write_through(&stamp, id.as_bytes())?;
    Ok(size)
}

/// Written to the disk itself: a power cut must not leave a file full of zeros behind the stamp.
fn write_through(p: &Path, data: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let mut f = std::fs::File::create(p)?;
    f.write_all(data)?;
    f.sync_all()
}

#[cfg(test)]
mod tests {
    use super::*;

    const V1: &[(&str, &[u8])] = &[("LICENSE.txt", b"ours"), ("licenses/MPL.txt", b"mpl"), ("sensors/GimboStats.Sensors.exe", b"one"), ("sensors/a.dll", b"a1")];
    const V2: &[(&str, &[u8])] = &[("LICENSE.txt", b"ours"), ("licenses/MPL.txt", b"mpl"), ("sensors/GimboStats.Sensors.exe", b"two"), ("sensors/a.dll", b"a2")];

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("gs-pack-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn an_elevated_copy_never_uses_the_profile() {
        let (here, profile) = (PathBuf::from("here"), Some(PathBuf::from("profile")));
        let of = |installed, elevated, there| places(here.clone(), profile.clone(), installed, elevated, there).into_iter().map(|(d, own)| (d.display().to_string(), own)).collect::<Vec<_>>();
        // portable: nothing beside the program
        assert_eq!(of(false, false, false), [("profile".to_string(), true)]);
        // updated from a version with a sensors folder: that one, the profile when it is read-only
        assert_eq!(of(false, false, true), [("here".to_string(), false), ("profile".to_string(), true)]);
        assert_eq!(of(true, false, false)[0], ("here".to_string(), true));
        for (installed, there) in [(false, false), (false, true), (true, false), (true, true)] {
            assert_eq!(of(installed, true, there), [("here".to_string(), installed)]);
        }
    }

    #[test]
    fn a_new_version_replaces_the_old_helper_even_in_use() {
        let d = scratch("update");
        put(V1, "1", &d, true, true).unwrap();
        assert!(complete(V1, "1", &d) && !complete(V2, "2", &d));
        // the helper of a copy still ending holds its library (a loaded one can be renamed, not replaced)
        let held = std::os::windows::fs::OpenOptionsExt::share_mode(std::fs::OpenOptions::new().read(true), 0x1 | 0x4).open(d.join("sensors/a.dll")).unwrap();
        put(V2, "2", &d, true, true).unwrap();
        drop(held);
        assert!(complete(V2, "2", &d));
        assert_eq!(std::fs::read(d.join("sensors/a.dll")).unwrap(), b"a2");
        assert_eq!(std::fs::read(d.join("sensors").join(HELPER)).unwrap(), b"two");
        assert!(!d.join("sensors/a.dll.new").exists());
        // one file taken away: put back
        std::fs::remove_file(d.join("sensors/a.dll")).unwrap();
        assert!(!complete(V2, "2", &d));
        put(V2, "2", &d, true, true).unwrap();
        assert!(complete(V2, "2", &d));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_failed_try_is_not_taken_for_complete() {
        let d = scratch("failed");
        put(V1, "1", &d, true, true).unwrap();
        // the library cannot be replaced: held without any sharing
        let held = std::os::windows::fs::OpenOptionsExt::share_mode(std::fs::OpenOptions::new().read(true), 0).open(d.join("sensors/a.dll")).unwrap();
        assert!(put(V2, "2", &d, true, true).is_err());
        drop(held);
        assert!(!complete(V1, "1", &d) && !complete(V2, "2", &d));
        put(V2, "2", &d, true, true).unwrap();
        assert!(complete(V2, "2", &d));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn files_of_others_and_newer_libraries_stay() {
        let d = scratch("keep");
        std::fs::create_dir_all(d.join("sensors")).unwrap();
        std::fs::write(d.join("LICENSE.txt"), "theirs").unwrap();
        // a real library: anything with a version is newer than a file without one
        let sys = std::env::var("SystemRoot").unwrap();
        let real = std::fs::read(Path::new(&sys).join(r"System32\version.dll")).unwrap();
        std::fs::write(d.join("sensors/a.dll"), &real).unwrap();
        put(V1, "1", &d, false, true).unwrap();
        assert_eq!(std::fs::read(d.join("LICENSE.txt")).unwrap(), b"theirs");
        assert_eq!(std::fs::read(d.join("sensors/a.dll")).unwrap(), real);
        // cut off in the middle of a library update: replaced whole, the backup goes
        std::fs::create_dir_all(d.join("sensors").join(crate::lhm::BACKUP)).unwrap();
        put(V1, "1", &d, false, true).unwrap();
        assert_eq!(std::fs::read(d.join("sensors/a.dll")).unwrap(), b"a1");
        assert!(!d.join("sensors").join(crate::lhm::BACKUP).exists());
        let _ = std::fs::remove_dir_all(&d);
    }
}
