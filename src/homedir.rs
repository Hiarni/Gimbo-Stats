//! The settings folder of a copy with administrator rights. The folder is the user's: any program
//! of theirs could lead it, or a file in it, elsewhere (a junction, %GIMBO_STATS_HOME%) and have
//! this copy write, replace or read there with rights they do not have. So everything done in it
//! is done without those rights (`as_user`): what the account could not do by itself fails.
//!
//! The shares of this very PC (`\\localhost\C$`) go by the sign-in, not by the rights given up,
//! and a link can lead there: so without a way into the network as well (`Limited`), unless the settings
//! folder is itself chosen on a network drive.

use std::cell::Cell;
use std::marker::PhantomData;
use std::path::Path;
use std::sync::OnceLock;
use windows::core::Result;
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Security::{
    CreateRestrictedToken, CreateWellKnownSid, GetTokenInformation, ImpersonateLoggedOnUser, RevertToSelf, SetTokenInformation, TokenGroups, TokenIntegrityLevel, TokenOwner, TokenUser, WinMediumLabelSid, DISABLE_MAX_PRIVILEGE, LUA_TOKEN,
    PSID, SID_AND_ATTRIBUTES, TOKEN_GROUPS, TOKEN_ADJUST_DEFAULT, TOKEN_ASSIGN_PRIMARY, TOKEN_DUPLICATE, TOKEN_IMPERSONATE, TOKEN_INFORMATION_CLASS, TOKEN_MANDATORY_LABEL, TOKEN_OWNER, TOKEN_QUERY, TOKEN_USER,
};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

const SE_GROUP_INTEGRITY: u32 = 0x20;

/// This process's token without what makes it an administrator's: the group only denies, no
/// privileges, medium integrity.
struct Limited(HANDLE);
// (a token handle may be used from every thread)
unsafe impl Send for Limited {}
unsafe impl Sync for Limited {}

impl Limited {
    /// Without `network` its own user and groups are also the only ones it is let in by: nothing
    /// changes on the drives of this PC, but Windows keeps such a token out of every share.
    fn new(network: bool) -> Result<Limited> {
        unsafe {
            let mut own = HANDLE::default();
            OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY | TOKEN_DUPLICATE | TOKEN_ASSIGN_PRIMARY | TOKEN_IMPERSONATE | TOKEN_ADJUST_DEFAULT, &mut own)?;
            let own = Limited(own);
            let (user, groups) = (own.read(TokenUser)?, own.read(TokenGroups)?);
            let groups = groups.as_ptr() as *const TOKEN_GROUPS;
            let groups = std::slice::from_raw_parts(std::ptr::addr_of!((*groups).Groups) as *const SID_AND_ATTRIBUTES, (*groups).GroupCount as usize);
            let mut only = vec![SID_AND_ATTRIBUTES { Sid: (*(user.as_ptr() as *const TOKEN_USER)).User.Sid, Attributes: 0 }];
            only.extend(groups.iter().filter(|g| g.Attributes & SE_GROUP_INTEGRITY == 0).map(|g| SID_AND_ATTRIBUTES { Sid: g.Sid, Attributes: 0 }));
            let mut token = HANDLE::default();
            CreateRestrictedToken(own.0, LUA_TOKEN | DISABLE_MAX_PRIVILEGE, None, None, (!network).then_some(&only[..]), &mut token)?;
            let limited = Limited(token);
            limited.lower()?;
            Ok(limited)
        }
    }

    unsafe fn read(&self, what: TOKEN_INFORMATION_CLASS) -> Result<Vec<u64>> {
        let mut len = 0;
        let _ = GetTokenInformation(self.0, what, None, 0, &mut len);
        let mut buf = vec![0u64; len as usize / 8 + 1];
        GetTokenInformation(self.0, what, Some(buf.as_mut_ptr() as *mut _), buf.len() as u32 * 8, &mut len)?;
        Ok(buf)
    }

    unsafe fn lower(&self) -> Result<()> {
        let mut sid = [0u32; 17]; // SECURITY_MAX_SID_SIZE, aligned
        let mut len = std::mem::size_of_val(&sid) as u32;
        let sid = PSID(sid.as_mut_ptr() as *mut _);
        CreateWellKnownSid(WinMediumLabelSid, None, sid, &mut len)?;
        let label = TOKEN_MANDATORY_LABEL { Label: SID_AND_ATTRIBUTES { Sid: sid, Attributes: SE_GROUP_INTEGRITY } };
        SetTokenInformation(self.0, TokenIntegrityLevel, &label as *const _ as *const _, std::mem::size_of_val(&label) as u32 + len)?;
        // new files belong to the user, not to the administrators
        let user = self.read(TokenUser)?;
        let owner = TOKEN_OWNER { Owner: (*(user.as_ptr() as *const TOKEN_USER)).User.Sid };
        SetTokenInformation(self.0, TokenOwner, &owner as *const _ as *const _, std::mem::size_of_val(&owner) as u32)
    }
}

impl Drop for Limited {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.0) };
    }
}

thread_local!(static DEPTH: Cell<u32> = const { Cell::new(0) });

/// This thread works without administrator rights while it lives (may be nested).
#[must_use]
pub struct AsUser {
    on: bool,
    _this_thread: PhantomData<*const ()>,
}

impl AsUser {
    fn with(token: Option<&Limited>) -> AsUser {
        if let Some(t) = token {
            DEPTH.with(|d| {
                // going on with full rights is no way out; it fails only when Windows has no memory left
                if d.get() == 0 && unsafe { ImpersonateLoggedOnUser(t.0) }.is_err() {
                    std::process::abort();
                }
                d.set(d.get() + 1);
            });
        }
        AsUser { on: token.is_some(), _this_thread: PhantomData }
    }
}

impl Drop for AsUser {
    fn drop(&mut self) {
        if self.on {
            DEPTH.with(|d| {
                d.set(d.get() - 1);
                if d.get() == 0 && unsafe { RevertToSelf() }.is_err() {
                    std::process::abort();
                }
            });
        }
    }
}

fn limited(network: bool) -> &'static Limited {
    static TOKENS: [OnceLock<Limited>; 2] = [OnceLock::new(), OnceLock::new()];
    // (never with full rights instead: it fails only when Windows is out of memory)
    TOKENS[network as usize].get_or_init(|| Limited::new(network).unwrap_or_else(|_| std::process::abort()))
}

/// Around every access to the settings folder. Only file work inside: no programs started, no
/// logon task. Without administrator rights nothing changes.
pub fn as_user() -> AsUser {
    if !crate::admin::is_elevated() {
        return AsUser::with(None);
    }
    let home = crate::util::config_dir();
    // (nested: the rights are given up already)
    let network = DEPTH.with(Cell::get) == 0 && on_network(&home) && {
        let _user = AsUser::with(Some(limited(true)));
        !on_own_share(&home)
    };
    AsUser::with(Some(limited(network)))
}

/// Chosen on a share or a network drive, by its name: where a link leads does not count.
fn on_network(dir: &Path) -> bool {
    use std::path::{Component, Prefix};
    match dir.components().next() {
        Some(Component::Prefix(p)) => match p.kind() {
            Prefix::UNC(..) | Prefix::VerbatimUNC(..) => true,
            Prefix::Disk(d) | Prefix::VerbatimDisk(d) => {
                let root = [d as u16, b':' as u16, b'\\' as u16, 0];
                const REMOTE: u32 = 4;
                unsafe { windows::Win32::Storage::FileSystem::GetDriveTypeW(windows::core::PCWSTR(root.as_ptr())) == REMOTE }
            }
            _ => false,
        },
        _ => false,
    }
}

/// `dir` lies on a share of this PC, or that cannot be told now (then no access would succeed either).
fn on_own_share(dir: &Path) -> bool {
    use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};
    use windows::Win32::Storage::FileSystem::{FileRemoteProtocolInfo, GetFileInformationByHandleEx, FILE_REMOTE_PROTOCOL_INFO};
    const BACKUP_SEMANTICS: u32 = 0x0200_0000;
    const LOOPBACK: u32 = 1;
    let mut found = None;
    for d in dir.ancestors() {
        match std::fs::OpenOptions::new().access_mode(0x80).custom_flags(BACKUP_SEMANTICS).open(d) {
            Ok(f) => found = Some(f),
            // not made yet: the folder it will be made in (ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND)
            Err(e) if matches!(e.raw_os_error(), Some(2 | 3)) => continue,
            // (a server that does not answer: not asked again for every folder above)
            Err(_) => {}
        }
        break;
    }
    found.is_none_or(|f| {
        #[repr(align(8))] // (refused otherwise)
        struct Aligned(FILE_REMOTE_PROTOCOL_INFO);
        let mut info = Aligned(FILE_REMOTE_PROTOCOL_INFO::default());
        let size = std::mem::size_of::<FILE_REMOTE_PROTOCOL_INFO>() as u32;
        // (fails for a folder on a drive of this PC)
        unsafe { GetFileInformationByHandleEx(HANDLE(f.as_raw_handle()), FileRemoteProtocolInfo, &mut info.0 as *mut _ as *mut _, size) }.is_ok() && info.0.Flags & LOOPBACK != 0
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Security::{TokenImpersonationLevel, SECURITY_IMPERSONATION_LEVEL};
    use windows::Win32::System::Threading::{GetCurrentThread, OpenThreadToken};

    /// None: the thread works with the rights of the process.
    fn level() -> Option<i32> {
        unsafe {
            let mut t = HANDLE::default();
            OpenThreadToken(GetCurrentThread(), TOKEN_QUERY, true, &mut t).ok()?;
            let (mut l, mut n) = (SECURITY_IMPERSONATION_LEVEL::default(), 0);
            GetTokenInformation(t, TokenImpersonationLevel, Some(&mut l as *mut _ as *mut _), 4, &mut n).unwrap();
            let _ = CloseHandle(t);
            Some(l.0)
        }
    }

    #[test]
    fn the_rights_are_given_up_and_come_back() {
        let token = Limited::new(false).unwrap();
        assert_eq!(level(), None);
        {
            let _a = AsUser::with(Some(&token));
            // SecurityImpersonation: files can be opened with it
            assert_eq!(level(), Some(2));
            drop(AsUser::with(Some(&token)));
            assert_eq!(level(), Some(2));
        }
        assert_eq!(level(), None);
    }

    /// (With administrator rights, as on GitHub, the first half proves the second.)
    #[test]
    fn a_junction_leads_only_where_the_user_may_write() {
        use std::os::windows::process::CommandExt;
        let base = std::env::temp_dir().join(format!("gs-homedir-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("mine")).unwrap();
        let link = |name: &str, to: &Path| {
            let out = std::process::Command::new("cmd").raw_arg(format!("/c mklink /J \"{}\" \"{}\"", base.join(name).display(), to.display())).output().unwrap();
            assert!(out.status.success());
            base.join(name).join(format!("gs-homedir-{}.txt", std::process::id()))
        };
        let protected = link("away", &crate::admin::protected_dirs()[0]);
        let moved = link("moved", &base.join("mine"));
        if crate::admin::is_elevated() {
            std::fs::write(&protected, "x").unwrap();
            std::fs::remove_file(&protected).unwrap();
        }
        let token = Limited::new(false).unwrap();
        {
            let _user = AsUser::with(Some(&token));
            assert!(std::fs::write(&protected, "x").is_err());
            // a folder of the user's own moved to another place goes on working
            crate::safefile::write(&moved, "v,1").unwrap();
            crate::safefile::write(&moved, "v,2").unwrap();
        }
        assert!(!protected.exists());
        assert_eq!(std::fs::read_to_string(base.join("mine").join(moved.file_name().unwrap())).unwrap(), "v,2");
        for l in ["away", "moved"] {
            std::fs::remove_dir(base.join(l)).unwrap();
        }
        let _ = std::fs::remove_dir_all(&base);
    }

    /// (The shares of the drives are open to administrators, and to who sits at the PC.)
    #[test]
    fn the_shares_of_this_pc_are_out_of_reach() {
        let share = Path::new(r"\\localhost\C$\Windows");
        assert!(!on_own_share(&std::env::temp_dir().join("not").join("there")));
        assert!(on_own_share(Path::new("")));
        if std::fs::metadata(share).is_ok() {
            assert!(on_own_share(share));
            let token = Limited::new(false).unwrap();
            let _user = AsUser::with(Some(&token));
            assert!(std::fs::metadata(share).is_err());
        }
    }

    #[test]
    fn the_network_only_for_a_folder_chosen_there() {
        assert!(on_network(Path::new(r"\\server\users$\me\GimboStats")));
        assert!(on_network(Path::new(r"\\?\UNC\server\users$\me")));
        for p in [r"C:\Users\me\GimboStats", r"\\?\C:\Users", r"\\?\GLOBALROOT\RPC Control", r"\\.\C:\Users", "relative"] {
            assert!(!on_network(Path::new(p)), "{p}");
        }
    }
}
