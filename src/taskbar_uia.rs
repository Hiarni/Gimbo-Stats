//! Explorer's own taskbar items through UI Automation (Windows 11 draws them in XAML, not as
//! windows). Cross-process and may block while Explorer is busy, so only on its own thread.

use std::sync::{Arc, Mutex};
use std::time::Duration;
use windows::core::{BSTR, VARIANT};
use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED};
use windows::Win32::UI::Accessibility::{
    AutomationElementMode_None, CUIAutomation, IUIAutomation, IUIAutomationCacheRequest, IUIAutomationCondition, IUIAutomationElement, TreeScope_Descendants, UIA_AutomationIdPropertyId,
    UIA_BoundingRectanglePropertyId, UIA_ClassNamePropertyId,
};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

/// Posted to the hidden window when the occupied span of the taskbar changed.
pub const WM_APP_TASKBAR_ITEMS: u32 = WM_APP + 4;

#[derive(Clone, Debug)]
pub struct Item {
    pub class: String,
    pub name: String,
    pub id: String,
    /// screen coordinates
    pub rect: RECT,
}

fn bstr(r: windows::core::Result<BSTR>) -> String {
    r.map(|b| b.to_string()).unwrap_or_default()
}

fn uia() -> windows::core::Result<IUIAutomation> {
    unsafe { CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER) }
}

/// Every UI Automation element below the taskbar window (diagnostics: `--taskbar-items`).
pub fn all_items(tray: HWND) -> windows::core::Result<Vec<Item>> {
    unsafe {
        let a = uia()?;
        let root = a.ElementFromHandle(tray)?;
        let all = root.FindAll(TreeScope_Descendants, &a.CreateTrueCondition()?)?;
        let mut out = Vec::new();
        for i in 0..all.Length()? {
            let e: IUIAutomationElement = all.GetElement(i)?;
            out.push(Item { class: bstr(e.CurrentClassName()), name: bstr(e.CurrentName()), id: bstr(e.CurrentAutomationId()), rect: e.CurrentBoundingRectangle().unwrap_or_default() });
        }
        Ok(out)
    }
}

/// The items that matter for placing the strip, in one cross-process call: task buttons and the
/// fixed buttons around them, with only their class, id and bounds (cached, no live references).
pub struct Query {
    uia: IUIAutomation,
    cond: IUIAutomationCondition,
    cache: IUIAutomationCacheRequest,
}

/// Automation ids of the fixed taskbar buttons (Windows 11).
const BUTTON_IDS: &[&str] = &["StartButton", "SearchButton", "TaskViewButton", "WidgetsButton", "CopilotButton", "ChatButton"];
const TASK_BUTTON_CLASS: &str = "Taskbar.TaskListButtonAutomationPeer";
/// Automation id of the clock and the notification button: on the taskbar of another display
/// (Windows 11) they are no window, so this is the only way to see where they start.
const TRAY_ID: &str = "SystemTrayIcon";

impl Query {
    pub fn new() -> windows::core::Result<Query> {
        unsafe {
            let uia = uia()?;
            let mut cond = uia.CreatePropertyCondition(UIA_ClassNamePropertyId, &VARIANT::from(TASK_BUTTON_CLASS))?;
            for id in BUTTON_IDS.iter().chain([TRAY_ID].iter()) {
                let c = uia.CreatePropertyCondition(UIA_AutomationIdPropertyId, &VARIANT::from(*id))?;
                cond = uia.CreateOrCondition(&cond, &c)?;
            }
            let cache = uia.CreateCacheRequest()?;
            cache.AddProperty(UIA_BoundingRectanglePropertyId)?;
            cache.AddProperty(UIA_ClassNamePropertyId)?;
            cache.AddProperty(UIA_AutomationIdPropertyId)?;
            cache.SetAutomationElementMode(AutomationElementMode_None)?;
            Ok(Query { uia, cond, cache })
        }
    }

    pub fn items(&self, tray: HWND) -> windows::core::Result<Vec<Item>> {
        unsafe {
            let root = self.uia.ElementFromHandle(tray)?;
            let arr = root.FindAllBuildCache(TreeScope_Descendants, &self.cond, &self.cache)?;
            let mut out = Vec::new();
            for i in 0..arr.Length()? {
                let e = arr.GetElement(i)?;
                out.push(Item { class: bstr(e.CachedClassName()), name: String::new(), id: bstr(e.CachedAutomationId()), rect: e.CachedBoundingRectangle().unwrap_or_default() });
            }
            Ok(out)
        }
    }
}

/// Run `f` on a fresh MTA thread (COM initialised there) and wait for it.
pub fn with_com<R: Send + 'static>(f: impl FnOnce() -> R + Send + 'static) -> Option<R> {
    std::thread::spawn(move || unsafe {
        let ok = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
        let r = f();
        if ok {
            CoUninitialize();
        }
        r
    })
    .join()
    .ok()
}

/// Horizontal spans of the taskbar's own items, screen x coordinates.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Occupied {
    /// right edge of the items at the left end (widgets / weather button), if any
    pub left_end: Option<i32>,
    /// the task list and the buttons around it (Start, search, task view): (first, last)
    pub middle: Option<(i32, i32)>,
    /// left edge of the clock / notification items at the right end, if any
    pub right_start: Option<i32>,
}

/// Classify the items: the middle group is everything from Start to the last task button; the
/// left group is what sits left of Start (the widgets button on a centred taskbar).
pub fn occupied(items: &[Item]) -> Occupied {
    let visible = |r: &RECT| r.right > r.left && r.bottom > r.top;
    // Copilot (Windows 11 22H2/23H2) sits at the far right, past the tray: like the widgets
    // button it ends a free span instead of stretching the middle group to the edge
    let is_widgets = |it: &Item| it.id == "WidgetsButton" || it.class.contains("WidgetsButton") || it.id == "CopilotButton";
    let is_middle = |it: &Item| !is_widgets(it) && (it.class == TASK_BUTTON_CLASS || BUTTON_IDS.contains(&it.id.as_str()) || it.class.contains("SearchBox"));
    let mut mid: Option<(i32, i32)> = None;
    for it in items.iter().filter(|it| visible(&it.rect) && is_middle(it)) {
        mid = Some(match mid {
            None => (it.rect.left, it.rect.right),
            Some((a, b)) => (a.min(it.rect.left), b.max(it.rect.right)),
        });
    }
    // the widgets button sits left of Start on a centred taskbar, right of the task buttons
    // (before the tray) on a left-aligned one
    let widgets: Vec<RECT> = items.iter().filter(|it| visible(&it.rect) && is_widgets(it)).map(|it| it.rect).collect();
    let right_of = |r: &RECT| mid.is_some_and(|(_, b)| r.left >= b);
    // (Copilot next to the task view is inside the middle group: it ends neither side)
    let left_of = |r: &RECT| mid.is_none_or(|(a, _)| r.left < a);
    let left_end = widgets.iter().filter(|r| left_of(r)).map(|r| r.right).max();
    let tray = items.iter().filter(|it| visible(&it.rect) && it.id == TRAY_ID).map(|it| it.rect.left);
    let right_start = tray.chain(widgets.iter().filter(|r| right_of(r)).map(|r| r.left)).min();
    Occupied { left_end, middle: mid, right_start }
}

/// Background watcher. It reads the taskbar items when poked (the hidden window forwards the
/// shell's window created / destroyed notifications, the moments task buttons come and go) and
/// otherwise every 30 seconds (pinned items, a changed setting), and posts
/// `WM_APP_TASKBAR_ITEMS` when the occupied spans changed. Idle, it costs Explorer nothing.
pub struct Watcher {
    latest: Arc<Mutex<Option<Occupied>>>,
    poke: std::sync::mpsc::Sender<()>,
}

/// Re-read this long after a poke: the task list animates new buttons in.
const SETTLE: Duration = Duration::from_millis(450);
const FALLBACK: Duration = Duration::from_secs(30);

impl Watcher {
    pub fn start(hidden: HWND, tray: HWND) -> Watcher {
        let latest: Arc<Mutex<Option<Occupied>>> = Arc::new(Mutex::new(None));
        let (poke, rx) = std::sync::mpsc::channel::<()>();
        let l = latest.clone();
        let (hidden, tray) = (hidden.0 as isize, tray.0 as isize);
        let _ = std::thread::Builder::new().name("taskbar-items".into()).spawn(move || unsafe {
            let com = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
            let mut last: Option<Occupied> = None;
            let mut failures = 0u32;
            let mut query: Option<Query> = None;
            // reads still to do: the first one now, a second one after a poke once the animation is over
            let mut again = true;
            loop {
                if query.is_none() {
                    // logged like a failed read: the first time, then every 30th (every pass is
                    // every 30 s and every window opened or closed)
                    query = Query::new()
                        .map_err(|e| {
                            failures += 1;
                            if failures == 1 || failures % 30 == 0 {
                                crate::log!("taskbar items: UI Automation unavailable: {e}");
                            }
                        })
                        .ok();
                }
                if let Some(q) = &query {
                    match q.items(HWND(tray as *mut _)) {
                        Ok(items) => {
                            failures = 0;
                            let occ = occupied(&items);
                            if last != Some(occ) {
                                last = Some(occ);
                                if let Ok(mut g) = l.lock() {
                                    *g = Some(occ);
                                }
                                let _ = PostMessageW(HWND(hidden as *mut _), WM_APP_TASKBAR_ITEMS, WPARAM(0), LPARAM(0));
                            }
                        }
                        Err(e) => {
                            failures += 1;
                            if failures == 1 || failures % 30 == 0 {
                                crate::log!("taskbar items: UI Automation failed: {e}");
                            }
                        }
                    }
                }
                let wait = if again { SETTLE } else { FALLBACK };
                again = false;
                match rx.recv_timeout(wait) {
                    Ok(()) => {
                        // a burst of pokes (several windows at once) is one read
                        std::thread::sleep(SETTLE);
                        while rx.try_recv().is_ok() {}
                        again = true;
                    }
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                    Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
                }
            }
            // the UI Automation objects go before COM does
            drop(query);
            if com {
                CoUninitialize();
            }
        });
        Watcher { latest, poke }
    }

    /// The task list may have changed: read it again soon.
    pub fn poke(&self) {
        let _ = self.poke.send(());
    }

    pub fn get(&self) -> Option<Occupied> {
        self.latest.lock().ok().and_then(|g| *g)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(class: &str, l: i32, r: i32) -> Item {
        Item { class: class.into(), name: String::new(), id: String::new(), rect: RECT { left: l, top: 1032, right: r, bottom: 1080 } }
    }

    #[test]
    fn spans_from_items() {
        let items = vec![
            item("Taskbar.WidgetsButtonAutomationPeer", 0, 160),
            Item { class: "ToggleButton".into(), name: String::new(), id: "StartButton".into(), rect: RECT { left: 680, top: 1032, right: 724, bottom: 1080 } },
            Item { class: "ToggleButton".into(), name: String::new(), id: "WidgetsButton".into(), rect: RECT { left: 0, top: 1032, right: 170, bottom: 1080 } },
            item("Taskbar.TaskListButtonAutomationPeer", 724, 768),
            item("Taskbar.TaskListButtonAutomationPeer", 1196, 1240),
            item("SystemTray.NormalButton", 1600, 1640),
            // collapsed items have empty rects
            item("Taskbar.TaskListButtonAutomationPeer", 0, 0),
        ];
        let o = occupied(&items);
        assert_eq!(o.left_end, Some(170));
        assert_eq!(o.middle, Some((680, 1240)));
        // left-aligned: the widgets button right of the task buttons ends the free space there
        let left = vec![
            Item { class: "ToggleButton".into(), name: String::new(), id: "StartButton".into(), rect: RECT { left: 0, top: 1032, right: 44, bottom: 1080 } },
            item("Taskbar.TaskListButtonAutomationPeer", 44, 400),
            item("Taskbar.WidgetsButtonAutomationPeer", 1400, 1560),
        ];
        let o = occupied(&left);
        assert_eq!((o.left_end, o.right_start), (None, Some(1400)));
        // Copilot past the tray does not make the middle group reach the right edge
        let copilot = vec![
            Item { class: "ToggleButton".into(), name: String::new(), id: "StartButton".into(), rect: RECT { left: 680, top: 1032, right: 724, bottom: 1080 } },
            item("Taskbar.TaskListButtonAutomationPeer", 724, 900),
            Item { class: "SystemTray.NormalButton".into(), name: String::new(), id: TRAY_ID.into(), rect: RECT { left: 1600, top: 1032, right: 1860, bottom: 1080 } },
            Item { class: "ToggleButton".into(), name: String::new(), id: "CopilotButton".into(), rect: RECT { left: 1870, top: 1032, right: 1910, bottom: 1080 } },
        ];
        let o = occupied(&copilot);
        assert_eq!((o.middle, o.right_start), (Some((680, 900)), Some(1600)));
        // Copilot between Start and the task buttons takes nothing from the left side
        let mut inside = copilot;
        inside[3].rect = RECT { left: 740, top: 1032, right: 780, bottom: 1080 };
        let o = occupied(&inside);
        assert_eq!((o.left_end, o.middle, o.right_start), (None, Some((680, 900)), Some(1600)));
    }
}
