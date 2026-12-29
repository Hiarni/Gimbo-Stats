//! Small data files (history of temperatures, last alerts) written so that a crash, a power cut or
//! a locked file never costs what was there: written beside the file, then put in its place; the
//! version before stays as ".bak".

use std::io::{Error, ErrorKind, Result, Write};
use std::path::Path;

/// The file's text when `valid` accepts it; damaged: the ".bak"'s; missing: that of a write cut
/// short (".tmp"), else None (deleted to start anew). Fails while the file, or its folder (a drive
/// not connected yet), cannot be read: then nothing may be written over it.
pub fn read(p: &Path, valid: fn(&str) -> bool) -> Result<Option<String>> {
    let _user = crate::homedir::as_user();
    match std::fs::read(p) {
        Ok(bytes) => {
            let text = String::from_utf8_lossy(&bytes).into_owned();
            if valid(&text) {
                return Ok(Some(text));
            }
            crate::log!("{} is damaged, kept as .bad", p.display());
            let _ = std::fs::copy(p, p.with_extension("csv.bad"));
        }
        Err(e) if e.kind() == ErrorKind::NotFound && p.parent().is_some_and(Path::is_dir) => {
            // (flushed before the first of the two renames of `put_in_place`: the newest there is)
            return sidecar(&p.with_extension("csv.tmp"), valid);
        }
        Err(e) => return Err(e),
    }
    sidecar(&p.with_extension("csv.bak"), valid)
}

fn sidecar(p: &Path, valid: fn(&str) -> bool) -> Result<Option<String>> {
    match std::fs::read(p) {
        Ok(b) => Ok(Some(String::from_utf8_lossy(&b).into_owned()).filter(|t| valid(t))),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

pub fn write(p: &Path, text: &str) -> Result<()> {
    let _user = crate::homedir::as_user();
    let dir = p.parent().ok_or_else(|| Error::from(ErrorKind::InvalidInput))?;
    std::fs::create_dir_all(dir)?;
    let tmp = p.with_extension("csv.tmp");
    // on the disk before it takes the place of the file (else a power cut can leave zeros)
    let done = std::fs::File::create(&tmp).and_then(|mut f| f.write_all(text.as_bytes()).and_then(|_| f.sync_all())).and_then(|_| put_in_place(&tmp, p));
    // (without the file it is all there is: `read` takes it)
    if done.is_err() && p.exists() {
        let _ = std::fs::remove_file(&tmp);
    }
    done
}

/// `tmp` takes the place of `p`, which stays as ".bak"; if it cannot, `p` comes back.
pub fn put_in_place(tmp: &Path, p: &Path) -> Result<()> {
    let _user = crate::homedir::as_user();
    let bak = p.with_extension("csv.bak");
    let moved = p.exists() && std::fs::rename(p, &bak).is_ok();
    std::fs::rename(tmp, p).inspect_err(|_| {
        if moved {
            let _ = std::fs::rename(&bak, p);
        }
    })
}

/// The version before too, when everything in the file was cleared.
pub fn drop_backup(p: &Path) {
    let _user = crate::homedir::as_user();
    let _ = std::fs::remove_file(p.with_extension("csv.bak"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_damaged_file_falls_back_to_the_one_before() {
        let dir = std::env::temp_dir().join(format!("gs-safefile-{}", std::process::id()));
        let p = dir.join("x.csv");
        let ok = |s: &str| s.starts_with("v,");
        // no folder: it may only not be there yet
        assert!(read(&p, ok).is_err());
        write(&p, "v,1\na\n").unwrap();
        write(&p, "v,1\nb\n").unwrap();
        assert_eq!(read(&p, ok).unwrap().as_deref(), Some("v,1\nb\n"));
        std::fs::write(&p, [0u8; 40]).unwrap();
        assert_eq!(read(&p, ok).unwrap().as_deref(), Some("v,1\na\n"));
        assert!(p.with_extension("csv.bad").exists() && !p.with_extension("csv.tmp").exists());
        // deleted by hand: stays deleted; stopped between the two renames: the newest counts
        std::fs::remove_file(&p).unwrap();
        assert!(matches!(read(&p, ok), Ok(None)));
        std::fs::write(p.with_extension("csv.tmp"), "v,1\nc\n").unwrap();
        assert_eq!(read(&p, ok).unwrap().as_deref(), Some("v,1\nc\n"));
        // held by another program: it cannot take the file's place, and stays
        {
            use std::os::windows::fs::OpenOptionsExt;
            let _held = std::fs::OpenOptions::new().read(true).share_mode(3).open(p.with_extension("csv.tmp")).unwrap();
            assert!(write(&p, "v,1\nd\n").is_err());
        }
        assert_eq!(read(&p, ok).unwrap().as_deref(), Some("v,1\nd\n"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
