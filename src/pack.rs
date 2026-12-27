//! The sensor helper with its libraries and the licence texts, carried inside the EXE (the
//! portable ZIP holds nothing else) and put into a folder at the first start of a version.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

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
pub fn base() -> Option<PathBuf> {
    /// the folder once it is found, or the last try that failed (a file in use: tried again)
    static BASE: Mutex<(Option<PathBuf>, Option<Instant>)> = Mutex::new((None, None));
    let mut g = BASE.lock().unwrap_or_else(|e| e.into_inner());
    if g.0.is_none() && g.1.is_none_or(|t| t.elapsed() > RETRY) {
        *g = (find(), Some(Instant::now()));
    }
    g.0.clone()
}

/// The settings ask for the folder with every drawing: not a new try each time.
const RETRY: Duration = Duration::from_secs(60);

fn find() -> Option<PathBuf> {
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
}

/// Where a portable copy keeps the files, with "all files in it are ours" (`GIMBO_STATS_HOME`: with
/// the settings, in a folder the user chose).
fn profile_dir() -> Option<(PathBuf, bool)> {
    match std::env::var_os("GIMBO_STATS_HOME") {
        Some(home) => Some((PathBuf::from(home), false)),
        None => std::env::var_os("LOCALAPPDATA").map(|l| (PathBuf::from(l).join("GimboStats"), true)),
    }
}

/// The folders to try in turn, each with "all files in it are ours".
fn places(here: PathBuf, profile: Option<(PathBuf, bool)>, installed: bool, elevated: bool, there: bool) -> Vec<(PathBuf, bool)> {
    let beside = (installed || elevated || there).then_some((here, installed));
    // (the profile is open to every program of the user: nothing an elevated copy may run)
    let profile = profile.filter(|_| !elevated);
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
        match replace_retry(&new, &to) {
            // (one still in use stays until the file is replaced again)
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
    // (without its config the helper may not load the kept libraries: no stamp, tried again)
    if !kept || crate::install::keep_library_config(&sensors) {
        write_through(&stamp, id.as_bytes())?;
    }
    Ok(size)
}

/// `update::replace`, tried again for a moment while a virus scanner looks at the file.
pub(crate) fn replace_retry(new: &Path, to: &Path) -> std::io::Result<Option<PathBuf>> {
    for _ in 0..4 {
        match crate::update::replace(new, to) {
            // ERROR_ACCESS_DENIED, ERROR_SHARING_VIOLATION, ERROR_LOCK_VIOLATION
            Err(e) if matches!(e.raw_os_error(), Some(5 | 32 | 33)) => std::thread::sleep(Duration::from_millis(250)),
            done => return done,
        }
    }
    crate::update::replace(new, to)
}

/// Removes what was unpacked into `dir`, a folder that holds other things too.
pub fn remove_from(dir: &Path) {
    remove_files(FILES, dir);
}

fn remove_files(files: &[(&str, &[u8])], dir: &Path) {
    let sensors = dir.join("sensors");
    if !sensors.join(STAMP).is_file() {
        return;
    }
    for (name, data) in files {
        let p = dir.join(name);
        // (a licence text of that name at the top may be another program's)
        if name.contains('/') || std::fs::read(&p).is_ok_and(|d| d == *data) {
            let _ = std::fs::remove_file(&p);
        }
    }
    // beside them in the helper's folder: libraries its own update added, what it left behind
    let _ = std::fs::remove_dir_all(sensors.join(crate::lhm::BACKUP));
    for e in std::fs::read_dir(&sensors).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().to_lowercase();
        // ("a.dll.old", "a.dll.new" too, not "values.old")
        let mut root = name.as_str();
        while let Some(r) = root.strip_suffix(".old").or(root.strip_suffix(".new")) {
            root = r;
        }
        if name == STAMP || name == "sensors.log" || name.starts_with("gimbostats.sensors.") || root.ends_with(".dll") {
            let _ = std::fs::remove_file(e.path());
        }
    }
    // only when nothing else is in them
    for sub in ["sensors", "licenses"] {
        let _ = std::fs::remove_dir(dir.join(sub));
    }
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
        let (here, profile) = (PathBuf::from("here"), Some((PathBuf::from("profile"), true)));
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
        // held only for a moment: the same try succeeds
        let held = std::os::windows::fs::OpenOptionsExt::share_mode(std::fs::OpenOptions::new().read(true), 0).open(d.join("sensors/a.dll")).unwrap();
        let release = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(300));
            drop(held);
        });
        put(V2, "2", &d, true, true).unwrap();
        release.join().unwrap();
        assert!(complete(V2, "2", &d));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn only_what_was_unpacked_is_removed_again() {
        const FILES: &[(&str, &[u8])] = &[("sensors/a.dll", b"1"), ("licenses/x.txt", b"MIT"), ("LICENSE.txt", b"GPL"), ("NOTES.txt", b"n")];
        let d = std::env::temp_dir().join(format!("gs-pack-remove-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        put(FILES, "1", &d, false, true).unwrap();
        for (f, text) in [("licenses/mine.txt", "x"), ("LICENSE.txt", "of another program"), ("sensors/added.dll", "x"), ("sensors/sensors.log", "x"), ("sensors/a.dll.old", "x")] {
            std::fs::write(d.join(f), text).unwrap();
        }
        remove_files(FILES, &d);
        assert!(d.join("licenses/mine.txt").exists() && d.join("LICENSE.txt").exists());
        assert!(!d.join("licenses/x.txt").exists() && !d.join("NOTES.txt").exists() && !d.join("sensors").exists());
        put(FILES, "1", &d, false, true).unwrap();
        std::fs::write(d.join("sensors/values.old"), "x").unwrap();
        remove_files(FILES, &d);
        assert!(d.join("sensors/values.old").exists() && !d.join("sensors/a.dll").exists());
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
        // its config could not be written (no helper that runs here): not complete, tried again
        assert!(!complete(V1, "1", &d));
        // cut off in the middle of a library update: replaced whole, the backup goes
        std::fs::create_dir_all(d.join("sensors").join(crate::lhm::BACKUP)).unwrap();
        put(V1, "1", &d, false, true).unwrap();
        assert_eq!(std::fs::read(d.join("sensors/a.dll")).unwrap(), b"a1");
        assert!(!d.join("sensors").join(crate::lhm::BACKUP).exists());
        let _ = std::fs::remove_dir_all(&d);
    }
}
