//! Icons of processes for the popup lists: the executable's shell icon (what Explorer shows),
//! converted to premultiplied BGRA once per executable and kept in a cache.

use std::collections::HashMap;

use windows::core::PWSTR;
use windows::Win32::Foundation::{CloseHandle, BOOL, HWND};
use windows::Win32::Graphics::Gdi::{
    DeleteObject, GetDC, GetDIBits, ReleaseDC, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
};
use windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES;
use windows::Win32::System::Threading::{IsWow64Process, OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE};
use windows::Win32::UI::Shell::{SHGetFileInfoW, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON, SHGFI_SMALLICON};
use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, ICONINFO};

use crate::util::pcwstr;

/// Premultiplied BGRA pixels, top-down.
#[derive(Clone)]
pub struct Image {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u32>,
}

#[derive(Default)]
pub struct IconCache {
    /// executable path -> icon, shared with the drawing code (None: no icon could be read;
    /// tried again after `RETRY`, a file being scanned or on a slow share may answer later)
    by_path: HashMap<String, (Option<std::rc::Rc<Image>>, std::time::Instant)>,
    /// pid -> executable path, so the handle dance happens once per process
    by_pid: HashMap<u32, Option<String>>,
    /// pid -> runs under WOW64 (a 32-bit process on 64-bit Windows)
    wow64: HashMap<u32, bool>,
    /// pid -> a handle with terminate rights could be opened
    killable: HashMap<u32, bool>,
    /// icons being read from a network drive, by their key in `by_path`
    loading: HashMap<String, std::sync::mpsc::Receiver<Option<Image>>>,
}

/// The file is on a disk of this PC. A share whose server is gone answers only after many
/// seconds: its icons are not read while drawing.
fn on_this_pc(path: &str) -> bool {
    // DRIVE_REMOVABLE, DRIVE_FIXED, DRIVE_CDROM, DRIVE_RAMDISK
    let Some(root) = path.get(..3).filter(|r| r.ends_with(":\\")) else { return false };
    let root = crate::util::wide(root);
    matches!(unsafe { windows::Win32::Storage::FileSystem::GetDriveTypeW(pcwstr(&root)) }, 2 | 3 | 5 | 6)
}

impl IconCache {
    /// The icon of `pid`'s executable, read on first use. `want` is the pixel size the caller
    /// will draw at; the shell's 32 px icon is taken when the small one would be upscaled.
    pub fn get(&mut self, pid: u32, want: i32) -> Option<std::rc::Rc<Image>> {
        const RETRY: std::time::Duration = std::time::Duration::from_secs(60);
        /// distinct executables kept; beyond that the cache starts over (a few KB each)
        const MAX: usize = 256;
        let path = self.by_pid.entry(pid).or_insert_with(|| exe_path(pid)).clone()?;
        let key = format!("{path}|{}", if want > 16 { 32 } else { 16 });
        let stale = match self.by_path.get(&key) {
            Some((Some(img), _)) => return Some(img.clone()),
            Some((None, at)) => at.elapsed() >= RETRY,
            None => true,
        };
        if !stale {
            return None;
        }
        if self.by_path.len() >= MAX {
            self.by_path.clear();
        }
        let large = want > 16;
        let img = if on_this_pc(&path) {
            load_icon(&path, large)
        } else {
            // on its own thread; the icon comes with the first drawing after it is there
            let rx = self.loading.entry(key.clone()).or_insert_with(|| {
                let (tx, rx) = std::sync::mpsc::channel();
                std::thread::spawn(move || {
                    unsafe {
                        let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED);
                    }
                    let _ = tx.send(load_icon(&path, large));
                });
                rx
            });
            match rx.try_recv() {
                Err(std::sync::mpsc::TryRecvError::Empty) => return None,
                answer => {
                    self.loading.remove(&key);
                    answer.ok().flatten()
                }
            }
        }
        .map(std::rc::Rc::new);
        self.by_path.insert(key, (img.clone(), std::time::Instant::now()));
        img
    }

    /// True for a 32-bit process on 64-bit Windows.
    pub fn is_32bit(&mut self, pid: u32) -> bool {
        *self.wow64.entry(pid).or_insert_with(|| wow64(pid))
    }

    /// True when this user may terminate the process (system and protected processes refuse
    /// a handle with PROCESS_TERMINATE, so no kill button is offered for them).
    pub fn can_kill(&mut self, pid: u32) -> bool {
        *self.killable.entry(pid).or_insert_with(|| unsafe {
            match OpenProcess(PROCESS_TERMINATE, false, pid) {
                Ok(h) => {
                    let _ = CloseHandle(h);
                    true
                }
                Err(_) => false,
            }
        })
    }

    /// Forget processes that are no longer listed, so pids reused later get a fresh lookup.
    pub fn retain_pids(&mut self, alive: &[u32]) {
        self.by_pid.retain(|pid, _| alive.contains(pid));
        self.wow64.retain(|pid, _| alive.contains(pid));
        self.killable.retain(|pid, _| alive.contains(pid));
    }
}

pub(crate) fn exe_path(pid: u32) -> Option<String> {
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len).is_ok();
        let _ = CloseHandle(h);
        if ok && len > 0 {
            Some(String::from_utf16_lossy(&buf[..len as usize]))
        } else {
            None
        }
    }
}

fn wow64(pid: u32) -> bool {
    unsafe {
        let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return false };
        let mut w = BOOL(0);
        let ok = IsWow64Process(h, &mut w).is_ok();
        let _ = CloseHandle(h);
        ok && w.as_bool()
    }
}

fn load_icon(path: &str, large: bool) -> Option<Image> {
    let wide = crate::util::wide(path);
    unsafe {
        let mut info = SHFILEINFOW::default();
        let flags = SHGFI_ICON | if large { SHGFI_LARGEICON } else { SHGFI_SMALLICON };
        let r = SHGetFileInfoW(pcwstr(&wide), FILE_FLAGS_AND_ATTRIBUTES(0), Some(&mut info), std::mem::size_of::<SHFILEINFOW>() as u32, flags);
        // SHFILEINFOW is packed on 32-bit targets: copy the handle out before using it
        let hicon = info.hIcon;
        if r == 0 || hicon.is_invalid() {
            return None;
        }
        let img = icon_to_image(hicon);
        let _ = DestroyIcon(hicon);
        img
    }
}

/// Pixels of an HICON: the colour bitmap's alpha when it has one, else the 1-bit mask.
unsafe fn icon_to_image(hicon: windows::Win32::UI::WindowsAndMessaging::HICON) -> Option<Image> {
    let mut ii = ICONINFO::default();
    GetIconInfo(hicon, &mut ii).ok()?;
    let hdc = GetDC(HWND::default());
    let read = |hbm: windows::Win32::Graphics::Gdi::HBITMAP| -> Option<(i32, i32, Vec<u32>)> {
        if hbm.is_invalid() {
            return None;
        }
        let mut bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32, ..Default::default() }, ..Default::default() };
        // first call: dimensions
        if GetDIBits(hdc, hbm, 0, 0, None, &mut bi, DIB_RGB_COLORS) == 0 {
            return None;
        }
        let w = bi.bmiHeader.biWidth;
        let h = bi.bmiHeader.biHeight.abs();
        if w <= 0 || h <= 0 || w > 512 || h > 512 {
            return None;
        }
        bi.bmiHeader.biHeight = -h; // top-down
        bi.bmiHeader.biPlanes = 1;
        bi.bmiHeader.biBitCount = 32;
        bi.bmiHeader.biCompression = BI_RGB.0;
        bi.bmiHeader.biSizeImage = 0;
        let mut px = vec![0u32; (w * h) as usize];
        if GetDIBits(hdc, hbm, 0, h as u32, Some(px.as_mut_ptr() as *mut _), &mut bi, DIB_RGB_COLORS) == 0 {
            return None;
        }
        Some((w, h, px))
    };
    let color = read(ii.hbmColor);
    let mask = read(ii.hbmMask);
    let _ = ReleaseDC(HWND::default(), hdc);
    if !ii.hbmColor.is_invalid() {
        let _ = DeleteObject(ii.hbmColor);
    }
    if !ii.hbmMask.is_invalid() {
        let _ = DeleteObject(ii.hbmMask);
    }
    let (w, h, mut px) = color?;
    let has_alpha = px.iter().any(|p| p >> 24 != 0);
    if has_alpha {
        // straight -> premultiplied
        for p in px.iter_mut() {
            let a = *p >> 24;
            if a == 255 {
                continue;
            }
            let ch = |shift: u32| ((*p >> shift) & 0xFF) * a / 255;
            *p = a << 24 | ch(16) << 16 | ch(8) << 8 | ch(0);
        }
    } else if let Some((mw, mh, mpx)) = mask {
        // the mask's first h rows: 1 = transparent
        if mw == w && mh >= h {
            for (i, p) in px.iter_mut().enumerate() {
                let transparent = mpx[i] & 0xFF_FFFF != 0;
                *p = if transparent { 0 } else { 0xFF00_0000 | (*p & 0xFF_FFFF) };
            }
        } else {
            for p in px.iter_mut() {
                *p |= 0xFF00_0000;
            }
        }
    } else {
        for p in px.iter_mut() {
            *p |= 0xFF00_0000;
        }
    }
    Some(Image { w, h, px })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icons_on_a_share_are_not_read_while_drawing() {
        assert!(on_this_pc(&std::env::current_exe().unwrap().display().to_string()));
        for path in ["\\\\nas\\tools\\x.exe", "\\\\?\\UNC\\nas\\x.exe", "", "ä", "\\Device\\Mup\\nas\\x.exe"] {
            assert!(!on_this_pc(path), "{path}");
        }
        // asked again and again meanwhile: nothing until the thread answers, then no new try
        let mut cache = IconCache::default();
        cache.by_pid.insert(1, Some("\\\\?\\no such file.exe".into()));
        let t = std::time::Instant::now();
        while cache.by_path.is_empty() && t.elapsed().as_secs() < 20 {
            assert!(cache.get(1, 16).is_none());
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(cache.loading.is_empty() && cache.by_path.len() == 1);
        assert!(cache.get(1, 16).is_none() && cache.loading.is_empty());
    }
}
