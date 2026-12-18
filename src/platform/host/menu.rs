//! Keep Windows keyboard navigation and dismissal, paint items with Studio colours.
use super::*;
use windows_sys::Win32::UI::Controls::{
    DRAWITEMSTRUCT, MEASUREITEMSTRUCT, ODS_CHECKED, ODS_SELECTED, ODT_MENU,
};
thread_local! {static LABELS:RefCell<Vec<String>>=const{RefCell::new(Vec::new())};}
/// Row height of a menu item, in logical pixels.
const ROW: i32 = 40;
/// Called when the popup window appears: round it, as Windows 11 does for its own
/// menus, and give it a hairline in the theme colours instead of the grey frame.
unsafe extern "system" fn shape(
    _: windows_sys::Win32::UI::Accessibility::HWINEVENTHOOK,
    _: u32,
    hwnd: HWND,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    if hwnd.is_null() {
        return;
    }
    let corners = DWMWCP_ROUND;
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWA_WINDOW_CORNER_PREFERENCE as _,
        &corners as *const _ as _,
        4,
    );
    let border = rgb(theme::surface(FAINT, dialog::DARK_MODE.get()));
    let _ = DwmSetWindowAttribute(hwnd, DWMWA_BORDER_COLOR as _, &border as *const _ as _, 4);
}
/// Picks the icon that tells an action apart at a glance; plain choices get none.
fn icon(label: &str) -> Option<&'static str> {
    let l = label.to_lowercase();
    [
        ("supprimer", "trash"),
        ("vider", "trash"),
        ("corbeille", "trash"),
        ("renommer", "pen"),
        ("note", "compose"),
        ("ouvrir", "play"),
        ("copier", "copy"),
        ("export", "export"),
        ("transcri", "audio"),
        ("tâche", "tasks"),
        ("partager", "out"),
        ("dossier", "open"),
        ("restaurer", "inbox"),
    ]
    .iter()
    .find(|(k, _)| l.contains(k))
    .map(|(_, i)| *i)
}
fn row(c: &mut Canvas, y: i32, label: &str, hot: bool, checked: bool) {
    c.round(0, y, c.w, ROW, 0, WHITE);
    // Same language as the app: ink for the current choice, red for deletions.
    let danger = label.starts_with("Supprimer") || label.starts_with("Vider");
    let tone = if danger { RED } else { INK };
    if hot {
        let tint = match (danger, c.dark) {
            (true, false) => 0xfdecea,
            (true, true) => 0x4a2125,
            _ => SOFT,
        };
        c.round(6, y + 3, c.w - 12, ROW - 6, 12, tint);
    }
    let x = match icon(label) {
        Some(name) => {
            c.symbol(name, [26, y + ROW / 2], 16, if danger { RED } else { DIM });
            48
        }
        None => 20,
    };
    if checked {
        c.symbol("tick", [c.w - 34, y + ROW / 2], 14, INK);
    }
    c.txt(
        x,
        y + (ROW - 23) / 2,
        c.w - x - 48,
        label,
        14,
        checked,
        tone,
    );
}
pub(super) fn previews(path: &std::path::Path) -> anyhow::Result<()> {
    for dark in [false, true] {
        let mut c = Canvas::new(380, ROW * 5, 1.);
        c.dark = dark;
        for (i, label) in [
            "Renommer la réunion",
            "Créer une note indépendante",
            "Équilibré",
            "Ouvrir l’enregistrement complet",
            "Supprimer la réunion de la bibliothèque",
        ]
        .iter()
        .enumerate()
        {
            row(&mut c, i as i32 * ROW, label, i == 1, i == 2);
        }
        c.png(&path.join(if dark {
            "Menu-sombre.png"
        } else {
            "Menu-clair.png"
        }))?;
    }
    Ok(())
}
pub(super) unsafe fn render(m: u32, l: LPARAM, k: f32) -> bool {
    if l == 0 {
        return false;
    }
    LABELS.with(|list| {
        let labels = list.borrow();
        if labels.is_empty() {
            return false;
        }
        if m == WM_MEASUREITEM {
            let d = &mut *(l as *mut MEASUREITEMSTRUCT);
            if d.CtlType != ODT_MENU {
                return false;
            }
            let Some(label) = labels.get(d.itemID.wrapping_sub(1) as usize) else {
                return false;
            };
            let mut c = Canvas::new(16, 16, k);
            d.itemWidth =
                ((c.width_of(label, 14, true) + 104).clamp(240, 680) as f32 * k).ceil() as _;
            d.itemHeight = (ROW as f32 * k).round() as _;
        } else {
            let d = &*(l as *const DRAWITEMSTRUCT);
            if d.CtlType != ODT_MENU {
                return false;
            }
            let Some(label) = labels.get(d.itemID.wrapping_sub(1) as usize) else {
                return false;
            };
            let r = d.rcItem;
            let (w, h) = (r.right - r.left, r.bottom - r.top);
            if w <= 0 || h <= 0 {
                return false;
            }
            let mut c = Canvas::new(w, h, k);
            c.dark = dialog::DARK_MODE.get();
            row(
                &mut c,
                0,
                label,
                d.itemState & ODS_SELECTED != 0,
                d.itemState & ODS_CHECKED != 0,
            );
            BitBlt(d.hDC, r.left, r.top, w, h, c.dc, 0, 0, SRCCOPY);
        }
        true
    })
}
pub fn choose(h: HWND, items: &[impl AsRef<str>], current: Option<usize>) -> Option<usize> {
    // A popup menu waits for a click: tests dismiss it.
    if cfg!(test) {
        return None;
    }
    unsafe {
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return None;
        }
        let bg = CreateSolidBrush(rgb(theme::surface(WHITE, dialog::DARK_MODE.get())));
        let info = MENUINFO {
            cbSize: size_of::<MENUINFO>() as _,
            fMask: MIM_BACKGROUND,
            hbrBack: bg,
            ..zeroed()
        };
        SetMenuInfo(menu, &info);
        let labels: Vec<_> = items
            .iter()
            .map(|s| s.as_ref().replace(['\r', '\n', '\t'], " "))
            .collect();
        for (i, label) in labels.iter().enumerate() {
            let name = wide(&label.replace('&', "&&"));
            AppendMenuW(
                menu,
                MF_STRING | if current == Some(i) { MF_CHECKED } else { 0 },
                i + 1,
                name.as_ptr(),
            );
            let item = MENUITEMINFOW {
                cbSize: size_of::<MENUITEMINFOW>() as _,
                fMask: MIIM_FTYPE,
                fType: MFT_OWNERDRAW,
                ..zeroed()
            };
            SetMenuItemInfoW(menu, i as u32, 1, &item);
        }
        let prev = LABELS.replace(labels);
        let mut p = POINT::default();
        GetCursorPos(&mut p);
        use windows_sys::Win32::{
            System::Threading::{GetCurrentProcessId, GetCurrentThreadId},
            UI::Accessibility::{SetWinEventHook, UnhookWinEvent},
        };
        // Out-of-context events are delivered by the menu's own message loop.
        let hook = SetWinEventHook(
            EVENT_SYSTEM_MENUPOPUPSTART,
            EVENT_SYSTEM_MENUPOPUPSTART,
            null_mut(),
            Some(shape),
            GetCurrentProcessId(),
            GetCurrentThreadId(),
            WINEVENT_OUTOFCONTEXT,
        );
        let selected = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_NONOTIFY, p.x, p.y, 0, h, null());
        if !hook.is_null() {
            UnhookWinEvent(hook);
        }
        LABELS.replace(prev);
        DestroyMenu(menu);
        DeleteObject(bg);
        (selected as usize)
            .checked_sub(1)
            .filter(|i| *i < items.len())
    }
}
#[test]
fn native_menu_size_and_paint() {
    unsafe {
        LABELS.replace(vec!["Équilibré".into()]);
        for scale in [1., 1.5, 2.] {
            let mut m = MEASUREITEMSTRUCT {
                CtlType: ODT_MENU,
                itemID: 1,
                ..zeroed()
            };
            assert!(render(WM_MEASUREITEM, &mut m as *mut _ as LPARAM, scale));
            assert_eq!(m.itemHeight, (ROW as f32 * scale) as u32);
            let dest = Canvas::new(m.itemWidth as _, m.itemHeight as _, scale);
            let mut d = DRAWITEMSTRUCT {
                CtlType: ODT_MENU,
                itemID: 1,
                hDC: dest.dc,
                itemState: ODS_SELECTED | ODS_CHECKED,
                rcItem: RECT {
                    left: 0,
                    top: 0,
                    right: m.itemWidth as _,
                    bottom: m.itemHeight as _,
                },
                ..zeroed()
            };
            assert!(render(WM_DRAWITEM, &mut d as *mut _ as LPARAM, scale));
            assert_eq!(
                GetPixel(
                    dest.dc,
                    m.itemWidth as i32 - (20. * scale) as i32,
                    m.itemHeight as i32 / 2
                ),
                rgb(SOFT)
            );
        }
        LABELS.replace(Vec::new());
    }
}
