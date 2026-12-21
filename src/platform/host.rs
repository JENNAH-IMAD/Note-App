use crate::{paint::*, Studio};
use std::{
    cell::RefCell,
    collections::VecDeque,
    mem::{size_of, zeroed},
    path::PathBuf,
    ptr::{null, null_mut},
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::{Dwm::*, Gdi::*},
    System::{
        DataExchange::*, LibraryLoader::GetModuleHandleW, Memory::*, Threading::CreateMutexW,
    },
    UI::{
        Controls::Dialogs::*, Controls::EM_SETSEL, HiDpi::*, Input::KeyboardAndMouse::*,
        Shell::ShellExecuteW, WindowsAndMessaging::*,
    },
};
thread_local! {
    static MODEL:RefCell<Option<Studio>>=const{RefCell::new(None)};
    static COMMANDS:RefCell<VecDeque<String>>=const{RefCell::new(VecDeque::new())};
}
pub fn free_space(root: &std::path::Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    extern "system" {
        fn GetDiskFreeSpaceExW(
            path: *const u16,
            available: *mut u64,
            total: *mut u64,
            free: *mut u64,
        ) -> i32;
    }
    let path: Vec<_> = root.as_os_str().encode_wide().chain([0]).collect();
    let mut available = 0;
    // The OS reads the terminated path and writes one u64 for the current user.
    let ok = unsafe { GetDiskFreeSpaceExW(path.as_ptr(), &mut available, null_mut(), null_mut()) };
    (ok != 0).then_some(available / 1_000_000_000)
}
const TRAY_MESSAGE: u32 = WM_APP + 19;
pub fn tray(h: HWND, add: bool) -> bool {
    use windows_sys::Win32::UI::Shell::*;
    unsafe {
        let mut data: NOTIFYICONDATAW = zeroed();
        data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        data.hWnd = h;
        data.uID = 1;
        data.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        data.uCallbackMessage = TRAY_MESSAGE;
        data.hIcon = LoadIconW(GetModuleHandleW(null()), IDI_APPLICATION);
        let tip = wide("NoteAI · Rappels actifs");
        data.szTip[..tip.len()].copy_from_slice(&tip);
        Shell_NotifyIconW(if add { NIM_ADD } else { NIM_DELETE }, &data) != 0
    }
}
pub fn queue(id: String) {
    COMMANDS.with(|q| q.borrow_mut().push_back(id));
}
pub fn redraw(h: HWND) {
    if !h.is_null() {
        unsafe {
            InvalidateRect(h, null(), 0);
        }
    }
}
#[path = "host/frame.rs"]
mod chrome;
#[cfg(test)]
mod crawl;
mod dialog;
mod inline;
pub(crate) use chrome::caption_action;
pub(crate) use dialog::previews;
pub use dialog::{confirm, confirm_delete, confirm_purge, input, message};
pub fn copy(h: HWND, text: &str) -> anyhow::Result<()> {
    unsafe {
        let b = wide(text);
        let mem = GlobalAlloc(GMEM_MOVEABLE, b.len() * 2);
        anyhow::ensure!(!mem.is_null(), "Presse-papiers indisponible");
        let ptr = GlobalLock(mem) as *mut u16;
        if ptr.is_null() {
            GlobalFree(mem);
            anyhow::bail!("Mémoire insuffisante")
        }
        ptr.copy_from_nonoverlapping(b.as_ptr(), b.len());
        GlobalUnlock(mem);
        if OpenClipboard(h) == 0 {
            GlobalFree(mem);
            anyhow::bail!("Presse-papiers occupé")
        }
        EmptyClipboard();
        let ok = SetClipboardData(13, mem);
        CloseClipboard();
        if ok.is_null() {
            GlobalFree(mem);
            anyhow::bail!("Échec de la copie")
        }
        Ok(())
    }
}
pub fn folder(h: HWND, p: &std::path::Path) {
    // Tests never open Explorer on the user's desktop.
    if cfg!(test) {
        return;
    }
    unsafe {
        let _ = ShellExecuteW(
            h,
            wide("open").as_ptr(),
            wide(&p.to_string_lossy()).as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        );
    }
}
pub fn file(h: HWND, ext: &str, name: &str) -> Option<PathBuf> {
    // The file picker is modal and would wait for a person: tests cancel it.
    if cfg!(test) {
        return None;
    }
    unsafe {
        let save = !ext.is_empty();
        let mut dialog: OPENFILENAMEW = zeroed();
        let mut buffer = vec![0u16; 32768];
        for (a, b) in buffer.iter_mut().zip(name.encode_utf16()) {
            *a = b
        }
        let filters = wide(&if save {
            format!("{} (*.{} )\0*.{}\0", ext.to_uppercase(), ext, ext)
        } else {
            "Réunions et médias\0*.mp4;*.webm;*.mov;*.mkv;*.avi;*.m4a;*.wav;*.mp3;*.flac;*.ogg;*.opus;*.aac;*.txt;*.vtt;*.srt;*.md;*.zip;*.ics\0".into()
        });
        let suffix = wide(ext);
        dialog.lStructSize = size_of::<OPENFILENAMEW>() as u32;
        dialog.hwndOwner = h;
        dialog.lpstrFile = buffer.as_mut_ptr();
        dialog.nMaxFile = buffer.len() as u32;
        dialog.lpstrFilter = filters.as_ptr();
        dialog.lpstrDefExt = suffix.as_ptr();
        dialog.Flags = OFN_NOCHANGEDIR
            | OFN_PATHMUSTEXIST
            | OFN_EXPLORER
            | if save {
                OFN_OVERWRITEPROMPT
            } else {
                OFN_FILEMUSTEXIST
            };
        let yes = if save {
            GetSaveFileNameW(&mut dialog)
        } else {
            GetOpenFileNameW(&mut dialog)
        };
        (yes != 0).then(|| {
            PathBuf::from(String::from_utf16_lossy(
                &buffer[..buffer.iter().position(|&n| n == 0).unwrap_or(buffer.len())],
            ))
        })
    }
}
fn name() -> Vec<u16> {
    wide("AppelStudio.Native.1")
}
// tauri-winres embeds Studio.ico as IDI_APPLICATION (32512) in our module.
// LR_SHARED gives Windows ownership of the cached per-size handles.
unsafe fn window_icons(h: HWND) {
    let dpi = GetDpiForWindow(h).max(96);
    for (kind, metric) in [(ICON_SMALL, SM_CXSMICON), (ICON_BIG, SM_CXICON)] {
        let size = GetSystemMetricsForDpi(metric, dpi);
        let icon = LoadImageW(
            GetModuleHandleW(null()),
            IDI_APPLICATION,
            IMAGE_ICON,
            size,
            size,
            LR_SHARED,
        );
        if !icon.is_null() {
            SendMessageW(h, WM_SETICON, kind as usize, icon as isize);
        }
    }
}
/// Exercise the actual resource in the packaged executable, without opening the library.
pub fn check_window_icons() -> anyhow::Result<()> {
    unsafe {
        let wnd = CreateWindowExW(
            0,
            wide("STATIC").as_ptr(),
            null(),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            0,
            0,
            320,
            120,
            null_mut(),
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        anyhow::ensure!(!wnd.is_null(), "Fenêtre de contrôle indisponible");
        frame(wnd);
        let ok = [ICON_SMALL, ICON_BIG]
            .iter()
            .all(|kind| SendMessageW(wnd, WM_GETICON, *kind as usize, 0) != 0);
        DestroyWindow(wnd);
        anyhow::ensure!(ok, "Logo de la fenêtre introuvable");
    }
    Ok(())
}
unsafe fn frame(h: HWND) {
    window_icons(h);
    let dark = dialog::DARK_MODE.get();
    let color = rgb(theme::surface(WHITE, dark));
    let border = rgb(if dark { 0x434343 } else { 0xdfdfdd });
    let corners = DWMWCP_ROUND;
    let _ = DwmSetWindowAttribute(h, DWMWA_BORDER_COLOR as _, &border as *const _ as _, 4);
    let _ = DwmSetWindowAttribute(
        h,
        DWMWA_WINDOW_CORNER_PREFERENCE as _,
        &corners as *const _ as _,
        4,
    );
    let immersive = i32::from(dark);
    let _ = DwmSetWindowAttribute(
        h,
        DWMWA_USE_IMMERSIVE_DARK_MODE as _,
        &immersive as *const _ as _,
        4,
    );
    let text = rgb(theme::text(INK, dark));
    let _ = DwmSetWindowAttribute(h, DWMWA_TEXT_COLOR as _, &text as *const _ as _, 4);
    let _ = DwmSetWindowAttribute(h, DWMWA_CAPTION_COLOR as _, &color as *const _ as _, 4);
}
pub unsafe fn show(h: HWND, on: bool) {
    if on {
        ShowWindow(
            h,
            if IsIconic(h) != 0 {
                SW_RESTORE
            } else {
                SW_SHOW
            },
        );
        SetForegroundWindow(h);
    } else {
        ShowWindow(h, SW_HIDE);
    }
}
/// Both views share Studio and the main window's timer. Only one is visible.
pub unsafe fn switch_view(s: &mut Studio, floating: bool) {
    KillTimer(s.main, ISLAND_TIMER);
    s.island_running = false;
    s.island_t = 0.;
    s.island_v = 0.;
    s.island_dismissed = false;
    // Opening the island unfolds it briefly, then it folds back into a pill.
    s.island_hold = floating.then(|| Instant::now() + Duration::from_millis(2200));
    s.expanded = false;
    s.hover.clear();
    s.down.clear();
    s.key_focus.clear();
    s.over = null_mut();
    if floating {
        position(s, true);
        show(s.mini, true);
        show(s.main, false);
        animate_island(s, false);
    } else {
        show(s.main, true);
        show(s.mini, false);
    }
}
/// 60 Hz redraw while a page transition or a hover fade is under way.
const MOTION_TIMER: usize = 11;
const PAGE_MOTION: Duration = Duration::from_millis(420);
const HOVER_MOTION: Duration = Duration::from_millis(140);
/// What the main window showed last: a page change starts a transition from it.
#[derive(Default)]
struct Motion {
    view: (i32, i32, usize, usize, usize, bool),
    frame: Vec<u32>,
    size: (i32, i32),
    since: Option<Instant>,
    hover: String,
    hover_since: Option<Instant>,
}
thread_local! {static MOTION: RefCell<Motion> = RefCell::new(Motion::default());}
/// Applies the transitions to the freshly drawn main frame; true while one runs.
fn animate_frame(s: &Studio, c: &mut Canvas, size: (i32, i32)) -> bool {
    MOTION.with_borrow_mut(|m| {
        let now = Instant::now();
        let view = (
            s.page as i32,
            s.planner as i32,
            s.tab,
            s.doc,
            s.index,
            s.detail.is_some(),
        );
        // A page, tab or document change, not a resize or the first frame.
        if view != m.view && m.size == size && !m.frame.is_empty() {
            m.since = Some(now);
        } else if m.size != size {
            m.since = None;
        }
        m.view = view;
        let mut running = false;
        if let Some(t0) = m.since {
            let t = t0.elapsed().as_secs_f32() / PAGE_MOTION.as_secs_f32();
            if t < 1. {
                // Below the tab strip, right of the sidebar.
                let left = s.side_width.max(0);
                c.reveal(&m.frame, [left, 40, c.w - left, c.h - 40], t);
                running = true;
            } else {
                m.since = None;
            }
        }
        if !running {
            // Snapshot only settled frames: a transition always starts from a clean one.
            c.snapshot_into(&mut m.frame);
        }
        m.size = size;
        running
    })
}
/// Hover fade progress for the hovered control (0 when it was just entered).
fn hover_mix(hover: &str) -> (f32, bool) {
    MOTION.with_borrow_mut(|m| {
        if m.hover != hover {
            m.hover = hover.to_owned();
            m.hover_since = Some(Instant::now());
        }
        let t = m.hover_since.map_or(1., |t0| {
            t0.elapsed().as_secs_f32() / HOVER_MOTION.as_secs_f32()
        });
        let t = t.min(1.);
        (1. - (1. - t) * (1. - t), t < 1.)
    })
}
const ISLAND_TIMER: usize = 7;
/// 60 Hz redraw of the main window while an island notification moves.
const TOAST_TIMER: usize = 9;
/// Starts the notification animation; the timer stops itself when it is over.
pub fn animate_toast(main: HWND) {
    unsafe { SetTimer(main, TOAST_TIMER, 16, None) };
}
/// Time the island stays unfolded after the cursor leaves it.
const ISLAND_GRACE: Duration = Duration::from_millis(380);
fn stop_island(s: &mut Studio) {
    if s.island_running {
        unsafe { KillTimer(s.main, ISLAND_TIMER) };
        s.island_running = false;
    }
}
/// Drives the Dynamic Island morph. `frame` is a 60 Hz animation tick; otherwise the
/// call only checks whether the island must open or close and starts the animation.
unsafe fn animate_island(s: &mut Studio, frame: bool) {
    if IsWindowVisible(s.mini) == 0 {
        stop_island(s);
        return;
    }
    let mut pt: POINT = zeroed();
    GetCursorPos(&mut pt);
    let over = WindowFromPoint(pt) == s.mini;
    if !over {
        s.island_dismissed = false;
    }
    let now = Instant::now();
    if (over && !s.island_dismissed) || !s.key_focus.is_empty() || !s.down.is_empty() {
        let grace = now + ISLAND_GRACE;
        s.island_hold = Some(s.island_hold.map_or(grace, |t| t.max(grace)));
    }
    // The 3-2-1 before a capture is shown unfolded, like a live activity.
    let open = s.expanded || s.countdown.is_some() || s.island_hold.is_some_and(|t| now < t);
    let goal = if open { 1. } else { 0. };
    let settled = (s.island_t - goal).abs() < 0.002 && s.island_v.abs() < 0.02;
    if !frame {
        if !settled && !s.island_running {
            s.island_running = true;
            SetTimer(s.main, ISLAND_TIMER, 16, None);
        } else if settled {
            // Applies size changes that need no animation, such as a capture starting.
            position(s, false);
        }
        return;
    }
    if settled {
        s.island_t = goal;
        s.island_v = 0.;
        stop_island(s);
    } else {
        // Under-damped spring (damping ratio ~0.7): fast, with a small Apple-like bounce.
        let dt = 1. / 60.;
        let accel = 240. * (goal - s.island_t) - 22. * s.island_v;
        s.island_v += accel * dt;
        s.island_t = (s.island_t + s.island_v * dt).clamp(-0.08, 1.08);
    }
    position(s, false);
}
/// Starts the island animation after a command changed its state.
pub unsafe fn morph(s: &mut Studio) {
    animate_island(s, false);
}

pub unsafe fn position(s: &Studio, center: bool) {
    let h = s.mini;
    let anchor = if center && IsWindowVisible(s.main) != 0 {
        s.main
    } else {
        h
    };
    let k = GetDpiForWindow(anchor).max(96) as f32 / 96.;
    let mut monitor: MONITORINFO = zeroed();
    monitor.cbSize = size_of::<MONITORINFO>() as _;
    GetMonitorInfoW(
        MonitorFromWindow(anchor, MONITOR_DEFAULTTONEAREST),
        &mut monitor,
    );
    let area = monitor.rcWork;
    // The island hangs from the top centre of the screen and morphs in place.
    let ((cw, ch), (ew, eh)) = s.island_size();
    let t = s.island_t;
    let w = (((cw + (ew - cw) * t) * k) / 2.).round() as i32 * 2;
    let ht = ((ch + (eh - ch) * t) * k).round() as i32;
    let radius = (s.island_radius(t) * k).round() as i32;
    let (x, y) = ((area.left + area.right - w) / 2, area.top);
    let mut r: RECT = zeroed();
    GetWindowRect(h, &mut r);
    if IsWindowVisible(h) != 0
        && (r.left, r.top, r.right - r.left, r.bottom - r.top) == (x, y, w, ht)
    {
        return;
    }
    // Flat top edge against the screen border, rounded bottom corners: the region
    // starts above the window so its upper corners are cut away.
    SetWindowRgn(
        h,
        CreateRoundRectRgn(0, -radius * 2, w + 1, ht + 1, radius * 2, radius * 2),
        1,
    );
    SetWindowPos(
        h,
        HWND_TOPMOST,
        x,
        y,
        w,
        ht,
        SWP_NOACTIVATE | SWP_SHOWWINDOW,
    );
    redraw(h);
}
fn with<F: FnOnce(&mut Studio)>(f: F) {
    MODEL.with(|x| {
        if let Ok(mut slot) = x.try_borrow_mut() {
            if let Some(s) = slot.as_mut() {
                f(s)
            }
        }
    })
}
fn toggle_command(mini: bool) -> &'static str {
    if mini {
        "open"
    } else {
        "mini"
    }
}
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let k = GetDpiForWindow(h).max(96) as f32 / 96.;
    let x = f32::round((l as i16) as f32 / k) as i32;
    let y = f32::round(((l >> 16) as i16) as f32 / k) as i32;
    if matches!(m, WM_NCHITTEST | WM_NCCALCSIZE | WM_NCACTIVATE)
        && GetWindowLongW(h, GWL_STYLE) as u32 & WS_THICKFRAME != 0
    {
        return match m {
            WM_NCHITTEST => chrome::region(
                h,
                POINT {
                    x: l as i16 as i32,
                    y: (l >> 16) as i16 as i32,
                },
                k,
            ),
            WM_NCCALCSIZE => chrome::adjust(h, l),
            _ => DefWindowProcW(h, m, w, -1),
        };
    }
    match m {
        WM_DRAWITEM | WM_MEASUREITEM if menu::render(m, l, k) => 1,
        WM_PAINT => {
            let mut p = zeroed();
            let dc = BeginPaint(h, &mut p);
            let mut rect = zeroed();
            GetClientRect(h, &mut rect);
            if rect.right > 0 && rect.bottom > 0 {
                with(|s| {
                    let mini = h == s.mini;
                    let mut c = Canvas::new(rect.right, rect.bottom, k);
                    c.hover = if s.over == h {
                        s.hover.clone()
                    } else {
                        String::new()
                    };
                    c.focus = s.key_focus.clone();
                    if s.over == h {
                        c.pressed.clone_from(&s.down);
                    }
                    // Only the window under the cursor tracks the hover fade.
                    let (mix, fading) = if s.over == h {
                        hover_mix(&c.hover)
                    } else {
                        (1., false)
                    };
                    c.hover_mix = mix;
                    c.motion = !cfg!(test);
                    let mut moving = fading;
                    if mini {
                        s.draw_mini(&mut c);
                        s.mini_hits = std::mem::take(&mut c.hits);
                    } else {
                        s.draw(&mut c);
                        s.hits = std::mem::take(&mut c.hits);
                        moving |= animate_frame(s, &mut c, (rect.right, rect.bottom));
                    }
                    moving |= c.moving;
                    if moving && !cfg!(test) {
                        SetTimer(s.main, MOTION_TIMER, 16, None);
                    }
                    BitBlt(dc, 0, 0, rect.right, rect.bottom, c.dc, 0, 0, SRCCOPY);
                    if !mini {
                        inline::layout(s, k);
                    }
                });
            }
            EndPaint(h, &p);
            0
        }
        WM_GETMINMAXINFO => {
            if GetWindowLongW(h, GWL_STYLE) as u32 & WS_POPUP == 0 {
                let d = &mut *(l as *mut MINMAXINFO);
                d.ptMinTrackSize.x = (930. * k) as i32;
                d.ptMinTrackSize.y = (635. * k) as i32;
            }
            0
        }
        WM_ERASEBKGND => 1,
        WM_CTLCOLOREDIT => {
            let dc = w as HDC;
            let dark = dialog::DARK_MODE.get();
            SetTextColor(dc, rgb(theme::text(INK, dark)));
            let bg = rgb(theme::surface(WHITE, dark));
            SetBkColor(dc, bg);
            SetDCBrushColor(dc, bg);
            GetStockObject(DC_BRUSH) as isize
        }
        WM_COMMAND if w & 0xffff == 81 && (w >> 16) == EN_CHANGE as usize => {
            with(|s| inline::changed(s, l as HWND));
            0
        }
        WM_TIMER => {
            with(|s| {
                if w == ISLAND_TIMER {
                    animate_island(s, true);
                    return;
                }
                if w == MOTION_TIMER {
                    // One frame per tick; the next paint re-arms the timer if still moving.
                    KillTimer(s.main, MOTION_TIMER);
                    redraw(s.main);
                    redraw(s.mini);
                    return;
                }
                if w == TOAST_TIMER {
                    // Repaints only while the notification grows or shrinks.
                    if s.toast_over() {
                        KillTimer(s.main, TOAST_TIMER);
                        s.toast = None;
                        // The pill goes back to its own width.
                        if IsWindowVisible(s.mini) != 0 {
                            position(s, false);
                        }
                        redraw(s.main);
                        redraw(s.mini);
                    } else if s.toast_moving() {
                        redraw(s.main);
                    }
                    return;
                }
                if w == 1 {
                    animate_island(s, false);
                    inline::flush(s, false);
                    if s.search_due
                        .is_some_and(|t| t.elapsed() >= std::time::Duration::from_millis(250))
                    {
                        s.search_due = None;
                        s.search_hits = if s.search.trim().is_empty() {
                            vec![]
                        } else {
                            crate::data::search(&s.root, &s.search).unwrap_or_default()
                        };
                        redraw(s.main);
                    }
                    s.tick();
                    if s.link.is_some() {
                        s.mobile_tick(!inline::handle().is_null());
                    }
                }
                s.update_deck();
            });
            0
        }
        TRAY_MESSAGE => {
            if matches!(l as u32, WM_LBUTTONUP | WM_RBUTTONUP) {
                tray(h, false);
                queue("open".into());
            }
            0
        }
        WAKE_MESSAGE => {
            // A double click or « NoteAI »: the Studio comes to the front.
            // An order keeps the screen as it is; the island answers.
            if crate::platform::voice::comes_forward(w) {
                tray(h, false);
                if !cfg!(test) {
                    come_forward();
                }
                queue("open".into());
            }
            if let Some(command) = crate::platform::voice::command(w) {
                queue(command);
            }
            0
        }
        WM_HOTKEY => {
            with(|s| {
                if s.rec.is_some() {
                    queue(
                        match w {
                            97 => "marker:quick",
                            99 => "pause",
                            100 => "record",
                            _ => "snap",
                        }
                        .into(),
                    )
                }
            });
            0
        }
        WM_CLOSE => {
            queue("exit".into());
            0
        }
        WM_MOUSEWHEEL => {
            let delta = ((w >> 16) as i16) as i32;
            with(|s| {
                if s.main == h {
                    let mut p = POINT {
                        x: l as i16 as i32,
                        y: (l >> 16) as i16 as i32,
                    };
                    ScreenToClient(h, &mut p);
                    inline::finish(s);
                    if p.x < (s.side_width as f32 * k) as i32 {
                        s.side_scroll = (s.side_scroll - delta / 2).clamp(0, s.side_max);
                    } else if s.has_list()
                        && p.x >= (s.list_bounds.0 as f32 * k) as i32
                        && p.x < (s.list_bounds.1 as f32 * k) as i32
                    {
                        s.list_scroll = (s.list_scroll - delta / 2).clamp(0, s.list_max)
                    } else {
                        s.scroll = (s.scroll - delta / 2).clamp(0, s.max_scroll)
                    }
                    redraw(h);
                }
            });
            0
        }
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK | WM_MOUSEMOVE | WM_LBUTTONUP => {
            with(|s| {
                let mini = s.mini == h;
                let hits = if mini { &s.mini_hits } else { &s.hits };
                let target = hits
                    .iter()
                    .rev()
                    .find(|it| it.has(x, y))
                    .map(|it| it.id.clone())
                    .unwrap_or_default();
                SetCursor(LoadCursorW(
                    null_mut(),
                    if target.is_empty() {
                        IDC_ARROW
                    } else {
                        IDC_HAND
                    },
                ));
                if m == WM_MOUSEMOVE {
                    if mini {
                        animate_island(s, false);
                    }
                    if s.hover != target || s.over != h {
                        let prev = s.over;
                        s.over = h;
                        s.hover = target;
                        redraw(h);
                        if prev != h {
                            redraw(prev)
                        }
                    }
                } else if m == WM_LBUTTONDOWN {
                    inline::finish(s);
                    s.key_focus.clear();
                    s.down = target;
                    redraw(h);
                    if s.down.starts_with("block-menu:") {
                        SetCapture(h);
                    }
                } else if m == WM_LBUTTONDBLCLK && mini && target.is_empty() {
                    position(s, true)
                } else if m == WM_LBUTTONUP {
                    if let Some(from) = s.down.strip_prefix("block-menu:") {
                        ReleaseCapture();
                        if let Some((kind, to)) = target.split_once(':') {
                            if matches!(kind, "block-menu" | "block" | "complete-block")
                                && from != to
                            {
                                queue(format!("move-block:{from}:{to}"));
                            }
                        }
                        redraw(h);
                    }
                    if !target.is_empty() && s.down == target {
                        if target == "seek" || target == "deck:seek" {
                            s.seek_x = x;
                        }
                        queue(target)
                    }
                    s.down.clear();
                    redraw(h);
                }
            });
            0
        }
        WM_KEYDOWN => {
            with(|s| {
                let mini = s.mini == h;
                let hits = if mini { &s.mini_hits } else { &s.hits };
                let key = w as u16;
                if !mini && key == VK_TAB && GetKeyState(VK_CONTROL as i32) < 0 {
                    queue("desk:next".into());
                } else if key == VK_TAB && !hits.is_empty() {
                    let d = if GetKeyState(VK_SHIFT as i32) < 0 {
                        hits.len() - 1
                    } else {
                        1
                    };
                    let n = hits
                        .iter()
                        .position(|it| it.id == s.key_focus)
                        .map(|i| (i + d) % hits.len())
                        .unwrap_or(0);
                    s.key_focus = hits[n].id.clone();
                    redraw(h);
                } else if !mini
                    && s.page == crate::Page::Home
                    && s.tab == 1
                    && !s.busy
                    && s.m().media.is_some()
                    && (key == VK_LEFT
                        || key == VK_RIGHT
                        || (key == VK_SPACE && s.key_focus.is_empty()))
                {
                    queue(
                        match key {
                            VK_LEFT => "deck:back",
                            VK_RIGHT => "deck:forward",
                            _ => "deck:toggle",
                        }
                        .into(),
                    );
                } else if key == VK_RETURN || key == VK_SPACE {
                    if hits.iter().any(|it| it.id == s.key_focus) {
                        queue(s.key_focus.clone());
                    } else if !mini && s.page == crate::Page::Edit {
                        queue("play".into());
                    }
                } else if !mini && key == VK_DELETE && !s.picked.is_empty() {
                    queue("bulk:delete".into());
                } else if key == VK_ESCAPE {
                    queue(if mini { "hide-mini" } else { "escape" }.into())
                } else if key == 77 && GetKeyState(VK_CONTROL as i32) < 0 {
                    queue(toggle_command(mini).into())
                } else if !mini && (key == VK_NEXT || key == VK_PRIOR) {
                    s.scroll =
                        (s.scroll + if key == VK_NEXT { 310 } else { -310 }).clamp(0, s.max_scroll);
                    redraw(h)
                } else if !mini && GetKeyState(VK_CONTROL as i32) < 0 {
                    match key {
                        65 => queue("bulk:all".into()),
                        84 => queue("desk:plus".into()),
                        87 => queue(format!("desk:close:{}", s.desktop.active)),
                        75 => queue("search".into()),
                        76 if GetKeyState(VK_SHIFT as i32) < 0 => queue("theme".into()),
                        78 => queue(
                            if s.page == crate::Page::Tasks {
                                "add-task"
                            } else {
                                "new-page"
                            }
                            .into(),
                        ),
                        79 => queue("import".into()),
                        90 => queue("undo".into()),
                        89 => queue("redo".into()),
                        70 => queue(if s.has_list() { "find" } else { "search" }.into()),
                        _ => (),
                    }
                }
            });
            0
        }
        WM_SIZE => {
            redraw(h);
            0
        }
        WM_DPICHANGED => {
            window_icons(h);
            let r = &*(l as *const RECT);
            SetWindowPos(
                h,
                null_mut(),
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_NOACTIVATE | SWP_NOZORDER,
            );
            with(|s| {
                if s.mini == h {
                    position(s, false)
                }
            });
            0
        }
        _ => DefWindowProcW(h, m, w, l),
    }
}
pub struct Instance(HANDLE);
impl Drop for Instance {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}
/// Sent by a second launch (double click, voice) to the Studio already open.
const WAKE_MESSAGE: u32 = WM_APP + 21;
/// Set when the voice listener opened this Studio: the signal of voice::signal,
/// sent as the wparam of the wake message to a Studio already open.
pub static WOKEN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// None when the Studio is already open: it has been brought to the front.
pub fn acquire_instance() -> anyhow::Result<Option<Instance>> {
    unsafe {
        let handle = CreateMutexW(null(), 0, wide("Local\\AppelStudio.Rust.v1").as_ptr());
        if handle.is_null() {
            return Err(std::io::Error::last_os_error().into());
        }
        let exists = GetLastError() == ERROR_ALREADY_EXISTS;
        let instance = Instance(handle);
        if !exists {
            return Ok(Some(instance));
        }
        let open = FindWindowW(name().as_ptr(), null());
        anyhow::ensure!(!open.is_null(), "NoteAI est déjà ouvert.");
        let voice = WOKEN.load(std::sync::atomic::Ordering::Relaxed);
        PostMessageW(open, WAKE_MESSAGE, voice, 0);
        Ok(None)
    }
}
/// Windows only lets the active app take the front. A tap on Alt counts as
/// input for this process, as when the user clicks the taskbar.
unsafe fn come_forward() {
    let mut keys: [INPUT; 2] = zeroed();
    for (i, k) in keys.iter_mut().enumerate() {
        k.r#type = INPUT_KEYBOARD;
        k.Anonymous.ki.wVk = VK_MENU;
        if i == 1 {
            k.Anonymous.ki.dwFlags = KEYEVENTF_KEYUP;
        }
    }
    SendInput(2, keys.as_ptr(), size_of::<INPUT>() as i32);
}
pub fn run(mut s: Studio) -> anyhow::Result<()> {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let inst = GetModuleHandleW(null());
        let icon = LoadIconW(inst, IDI_APPLICATION);
        for editor in [false, true] {
            let class = if editor {
                wide("AppelStudio.Field")
            } else {
                name()
            };
            let wc = WNDCLASSW {
                style: CS_DBLCLKS | CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: if editor {
                    Some(dialog::askproc)
                } else {
                    Some(proc)
                },
                hInstance: inst,
                lpszClassName: class.as_ptr(),
                hIcon: if icon.is_null() {
                    LoadIconW(null_mut(), IDI_APPLICATION)
                } else {
                    icon
                },
                hCursor: LoadCursorW(null_mut(), IDC_ARROW),
                hbrBackground: if editor {
                    (COLOR_WINDOW + 1) as _
                } else {
                    null_mut()
                },
                ..zeroed()
            };
            anyhow::ensure!(RegisterClassW(&wc) != 0, "Fenêtre Windows indisponible.");
        }
        let mut area: RECT = zeroed();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut area as *mut _ as _, 0);
        let k = GetDpiForSystem() as f32 / 96.;
        let w = ((1315. * k) as i32).min(area.right - area.left);
        let h = ((851. * k) as i32).min(area.bottom - area.top);
        s.main = CreateWindowExW(
            0,
            name().as_ptr(),
            wide("NoteAI").as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            (area.left + area.right - w) / 2,
            (area.top + area.bottom - h) / 2,
            w,
            h,
            null_mut(),
            null_mut(),
            inst,
            null(),
        );
        s.mini = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            name().as_ptr(),
            wide("NoteAI Mini").as_ptr(),
            WS_POPUP,
            0,
            0,
            390,
            60,
            null_mut(),
            null_mut(),
            inst,
            null(),
        );
        anyhow::ensure!(
            !s.main.is_null() && !s.mini.is_null(),
            "Initialisation Windows impossible."
        );
        let main = s.main;
        s.track_view();
        dialog::DARK_MODE.set(s.store.prefs.dark);
        frame(main);
        let mini = s.mini;
        let compact = s.store.prefs.mini;
        MODEL.with(|model| model.replace(Some(s)));
        SetTimer(main, 1, 140, None);
        #[cfg(test)]
        {
            use crate::{Page, Store};
            for dark in [false, true] {
                dialog::DARK_MODE.set(dark);
                for (value, multi) in [("Réunion de Sara", false), ("Bonjour\nمرحبا", true)] {
                    assert_eq!(input(main, "Titre", value, multi).as_deref(), Some(value));
                }
                assert!(!confirm(main, "Annuler ?"));
                message(main, "Opération terminée");
                assert!(!confirm_recording(mini, "Microphone", ""));
                assert!(!confirm_recording(
                    main,
                    "Son du PC",
                    "Microphone indisponible"
                ));
            }
            dialog::DARK_MODE.set(false);
            for id in [
                "page:dashboard",
                "theme",
                "compact",
                "kanban",
                "page:rec",
                "page:edit",
                "page:tasks",
                "page:memory",
                "page:export",
                "page:prefs",
                "lang:fr",
                "mode:balanced",
            ] {
                with(|s| s.act(id).unwrap());
                SendMessageW(main, WM_PAINT, 0, 0);
            }
            SendMessageW(mini, WM_PAINT, 0, 0);
            with(|s| {
                assert!(!s.hits.is_empty() && !s.mini_hits.is_empty());
                assert!(s.page == Page::Settings);
                for expanded in [false, true] {
                    s.expanded = expanded;
                    let mut c = Canvas::new(780, 552, 2.);
                    s.draw_mini(&mut c);
                    for (x, id) in [(295, "open"), (328, "more"), (361, "exit")] {
                        let hits: Vec<_> = c.hits.iter().filter(|a| a.has(x, 30)).collect();
                        assert_eq!(hits.len(), 1);
                        assert_eq!(hits[0].id, id);
                    }
                    assert!(c.hits.iter().any(|a| a.id == toggle_command(true)));
                }
                // The resting pill is one zone that keeps the island unfolded.
                let mut pill = Canvas::new(464, 76, 2.);
                s.draw_mini(&mut pill);
                assert_eq!(pill.hits.len(), 1);
                assert_eq!(pill.hits[0].id, "more");
                let ctrl = std::sync::Arc::new(crate::capture::Control::default());
                s.rec = Some(ctrl.clone());
                s.expanded = true;
                let mut draw = |frame| {
                    s.pulse_frame = frame;
                    let mut c = Canvas::new(390, 276, 1.);
                    s.draw_mini(&mut c);
                    (GetPixel(c.dc, 64, 20), GetPixel(c.dc, 56, 20))
                };
                let idle = draw(0);
                ctrl.started
                    .store(true, std::sync::atomic::Ordering::Relaxed);
                let small = draw(0);
                let large = draw(6);
                assert_ne!(idle.0, small.0);
                assert_eq!(small.0, large.0);
                assert_ne!(small.1, large.1);
                ctrl.paused
                    .store(true, std::sync::atomic::Ordering::Relaxed);
                assert_eq!(draw(0), draw(6));
                s.expanded = false;
                let mut narrow = Canvas::new(195, 54, 1.5);
                s.draw_mini(&mut narrow);
                assert_eq!(narrow.hits.len(), 1);
                assert!(narrow.hits[0].has(65, 18));
                let mut strip = Canvas::new(780, 552, 2.);
                s.draw_mini(&mut strip);
                for (id, x) in [
                    ("pause", 185),
                    ("record", 238),
                    ("more", 327),
                    ("open", 293),
                ] {
                    assert_eq!(
                        strip
                            .hits
                            .iter()
                            .filter(|hit| hit.has(x, 30) && hit.id == id)
                            .count(),
                        1
                    );
                }
                s.rec = None;
                let orig = (s.mic, s.pc, s.video, s.expanded, s.busy);
                s.expanded = true;
                for mask in 0..16 {
                    s.mic = mask & 1 != 0;
                    s.pc = mask & 2 != 0;
                    s.video = mask & 4 != 0;
                    s.busy = mask & 8 != 0;
                    let mut c = Canvas::new(585, 414, 1.5);
                    s.draw_mini(&mut c);
                    for (y, id) in [(88, "mic-source"), (131, "pc"), (174, "video")] {
                        let hits: Vec<_> = c.hits.iter().filter(|a| a.has(340, y)).collect();
                        assert_eq!(hits.len(), 1);
                        assert_eq!(hits[0].id, id);
                    }
                    assert_eq!(
                        c.hits.iter().any(|a| a.id == "record"),
                        !s.busy && (s.pc || s.mic)
                    );
                }
                (s.mic, s.pc, s.video, s.expanded, s.busy) = orig;
                for (w, h) in [(914, 596), (930, 610), (1260, 805)] {
                    s.compact = w == 930;
                    let mut c = Canvas::new(w, h, 1.);
                    s.draw(&mut c);
                    let nav: Vec<_> = c
                        .hits
                        .iter()
                        .filter(|hit| hit.r[0] + hit.r[2] <= s.side_width)
                        .collect();
                    assert!(nav.iter().any(|a| a.id == toggle_command(false)));
                    for a in &nav {
                        for b in &nav {
                            if a.id != b.id {
                                assert!(
                                    a.r[1] + a.r[3] <= b.r[1]
                                        || b.r[1] + b.r[3] <= a.r[1]
                                        || a.r[0] + a.r[2] <= b.r[0]
                                        || b.r[0] + b.r[2] <= a.r[0],
                                    "{} overlaps {}",
                                    a.id,
                                    b.id
                                );
                            }
                        }
                    }
                }
                assert_eq!(Store::load(&s.root).unwrap().prefs.lang, "fr");
                s.store
                    .personal
                    .add_task("Rédiger le devis", "", "2027-01-31")
                    .unwrap();
                let task_id = format!("task:{}:0", s.store.meetings.len());
                for (command, expected) in [
                    ("page:rec", "diagnose"),
                    ("page:tasks", "planner:calendar"),
                    ("planner:calendar", "month:next"),
                    ("day:2027-01-31", task_id.as_str()),
                    (&task_id, "plan:alarm"),
                    ("task:back", "day:2027-01-31"),
                    ("month:next", "day:2027-02-01"),
                    ("planner:notes", "notebook:requirements"),
                    ("planner:list", task_id.as_str()),
                    (&task_id, "plan:log"),
                    ("escape", "planner:notes"),
                ] {
                    s.act(command).unwrap();
                    for (width, height) in [(930, 610), (1260, 805)] {
                        let mut c = Canvas::new(width, height, 1.);
                        s.draw(&mut c);
                        assert!(
                            c.hits.iter().any(|hit| hit.id == expected),
                            "missing {expected} after {command}"
                        );
                    }
                }
                // Discarding a capture: refusing the question keeps it running, and a
                // confirmed discard leaves neither a meeting nor a file behind.
                use std::sync::atomic::Ordering::Relaxed;
                let meetings = s.store.meetings.len();
                let medias = s.root.join("medias");
                std::fs::create_dir_all(&medias).unwrap();
                s.file = medias.join("jetee.wav");
                let shot = s.file.with_extension("12.png");
                for f in [
                    s.file.clone(),
                    s.file.with_extension("micro.wav"),
                    s.file.with_extension("pc.wav"),
                    shot.clone(),
                ] {
                    std::fs::write(f, b"x").unwrap();
                }
                s.pending_items.push(crate::Evidence {
                    file: Some(shot.clone()),
                    ..Default::default()
                });
                s.page = Page::Record;
                s.rec = Some(Default::default());
                s.busy = true;
                for (width, height) in [(930, 610), (1260, 805)] {
                    let mut c = Canvas::new(width, height, 1.);
                    s.draw(&mut c);
                    for id in ["discard", "record", "pause", "marker"] {
                        assert_eq!(
                            c.hits.iter().filter(|hit| hit.id == id).count(),
                            // The card and the status bar capsule both offer it.
                            if id == "marker" { 1 } else { 2 },
                            "{id} à {width}"
                        );
                    }
                }
                s.act("discard").unwrap();
                let ctrl = s.rec.clone().unwrap();
                assert!(!ctrl.stop.load(Relaxed) && !ctrl.paused.load(Relaxed));
                assert!(!s.record_discard);
                s.record_discard = true;
                ctrl.stop.store(true, Relaxed);
                let file = s.file.clone();
                s.finish(Ok(crate::Done::Recorded(file.clone()))).unwrap();
                assert!(s.rec.is_none() && !s.busy && s.pending_items.is_empty());
                assert_eq!(s.store.meetings.len(), meetings);
                assert_eq!(std::fs::read_dir(&medias).unwrap().count(), 0);
                assert!(s.status.starts_with("Enregistrement supprimé"));
                assert!(s.toast.as_ref().is_some_and(|t| t.2 == 2));
                // The record button cancels a running 3-2-1 without starting anything.
                s.countdown = Some((Instant::now(), false, None));
                assert_eq!(s.countdown_left(), Some(3));
                s.act("record").unwrap();
                assert!(s.countdown.is_none() && s.rec.is_none() && !s.busy);
                // So does "Annuler le démarrage", which sends "discard".
                s.countdown = Some((Instant::now(), false, None));
                s.act("discard").unwrap();
                assert!(s.countdown.is_none() && s.rec.is_none() && !s.busy);
                // The duration limit stops and saves with the proposed title, unasked.
                let ctrl = std::sync::Arc::new(crate::capture::Control::default());
                ctrl.started.store(true, Relaxed);
                s.rec = Some(ctrl.clone());
                std::fs::write(&s.file, vec![0u8; 44 + 32_000 * 60]).unwrap();
                s.store.prefs.max_minutes = 1;
                s.capture_limits();
                assert!(ctrl.stop.load(Relaxed) && s.record_title.is_some());
                s.store.prefs.max_minutes = 0;
                s.record_title = None;
                s.rec = None;
                s.busy = false;
                std::fs::remove_file(&s.file).unwrap();
                // Dictated words: a note and a task are added, nothing is removed.
                use crate::platform::voice::Dictation;
                let pages = s.store.pages.len();
                s.dictate(Dictation::Note("rappeler Sara pour le devis".into()))
                    .unwrap();
                assert_eq!(s.store.pages.len(), pages + 1);
                let page = s.store.pages.last().unwrap();
                assert!(page.title.starts_with("Note vocale"));
                assert_eq!(page.blocks[0].text, "rappeler Sara pour le devis");
                let tasks = s.store.personal.manual.len();
                let tomorrow =
                    (chrono::Local::now().date_naive() + chrono::Days::new(1)).to_string();
                s.dictate(Dictation::Task {
                    title: "envoyer le devis".into(),
                    due: Some(tomorrow.clone()),
                })
                .unwrap();
                let task = s.store.personal.manual.last().unwrap();
                assert_eq!(s.store.personal.manual.len(), tasks + 1);
                assert_eq!(task.due.as_deref(), Some(tomorrow.as_str()));
                // A title without a meeting changes nothing.
                s.dictate(Dictation::Title("Point hebdo".into())).unwrap();
                assert!(s.record_title.is_none());
                // With one, it stops and names it.
                let ctrl = std::sync::Arc::new(crate::capture::Control::default());
                s.rec = Some(ctrl.clone());
                s.dictate(Dictation::Title("Point hebdo".into())).unwrap();
                assert!(ctrl.stop.load(Relaxed));
                assert_eq!(s.record_title.as_deref(), Some("Point hebdo"));
                // Windows already stopped it: the name replaces the proposed one.
                s.dictate(Dictation::Title("Revue client".into())).unwrap();
                assert_eq!(s.record_title.as_deref(), Some("Revue client"));
                s.record_title = None;
                s.rec = None;
                // A question about nothing in the meetings asks no model.
                s.dictate(Dictation::Ask("zzqx inconnu wkp ?".into()))
                    .unwrap();
                assert!(!s.busy && !s.voice_asked);
            });
            inline::check_editor(main);
            with(|s| {
                s.compact = false;
                for i in 0..60 {
                    let id = s.store.new_page(None);
                    s.store.pages[id].favorite = i % 3 == 0;
                }
                s.act("session:new").unwrap();
                let note = s.doc;
                for (w, h) in [(914, 596), (930, 610), (1307, 841)] {
                    for scroll in [0, 5000] {
                        s.side_scroll = scroll;
                        let mut view = Canvas::new(w, h, 1.);
                        s.draw(&mut view);
                        for id in [
                            "session:new",
                            "blank",
                            "pages",
                            "page:all",
                            "page:rec",
                            "memory-shortcut",
                            "page:tasks",
                            "planner:agenda",
                            "page:edit",
                            "page:export",
                            "trash",
                            "mic",
                            "pc",
                            "video",
                            "diagnose",
                            "session:record",
                            "session:body",
                        ] {
                            assert!(
                                view.hits
                                    .iter()
                                    .any(|v| v.id == id && v.r[1] >= 0 && v.r[1] + v.r[3] <= h),
                                "{id} absent à {w} × {h}"
                            );
                        }
                    }
                }
                s.act("pages").unwrap();
                for width in [914, 1150] {
                    let mut view = Canvas::new(width, 700, 1.);
                    s.draw(&mut view);
                    for id in [
                        "new-page-directory",
                        "session:new:directory",
                        "template:new:0",
                        "template:new:1",
                        "template:new:2",
                        &format!("note-action:edit:{note}"),
                        &format!("note-action:archive:{note}"),
                    ] {
                        let a = view
                            .hits
                            .iter()
                            .find(|v| v.id == id)
                            .unwrap_or_else(|| panic!("absent {id}"));
                        let [x, y, w, h] = a.r;
                        assert_eq!(
                            view.hits
                                .iter()
                                .filter(|v| v.has(x + w / 2, y + h / 2))
                                .count(),
                            1,
                            "{id}"
                        );
                    }
                }
                s.act(&format!("note-action:edit:{note}")).unwrap();
                assert_eq!(s.pending_edit.take().as_deref(), Some("session:body"));
                s.record_doc = Some(note);
                s.live_transcript = "واخا\nle devis".into();
                s.live = "Résumé".into();
                s.live_summary = true;
                assert_eq!(s.session_text(), "واخا\nle devis");
                s.record_doc = None;
                s.act("speech:ma").unwrap();
                assert_eq!(s.store.prefs.speech, "ma");
                s.act("template:new:1").unwrap();
                assert!(!s.in_session());
                let plan = s.doc;
                s.act("pages").unwrap();
                s.act(&format!("note-action:edit:{plan}")).unwrap();
                assert_eq!(s.pending_edit.take().as_deref(), Some("title"));
                s.act("session:new:directory").unwrap();
                assert!(s.in_session());
                s.act(&format!("note-action:favorite:{note}")).unwrap();
                assert!(s.store.pages[note].favorite);
                s.act(&format!("note-action:duplicate:{note}")).unwrap();
                assert_ne!(s.doc, note);
                let copy = s.doc;
                s.act(&format!("note-action:archive:{copy}")).unwrap();
                assert!(s.store.pages[copy].trashed);
                s.act("trash").unwrap();
                let mut trash = Canvas::new(930, 610, 1.);
                s.draw(&mut trash);
                for action in ["untrash", "purge-note"] {
                    let hit = trash
                        .hits
                        .iter()
                        .find(|v| v.id == format!("{action}:{copy}"))
                        .unwrap();
                    let [x, y, w, h] = hit.r;
                    assert_eq!(
                        trash
                            .hits
                            .iter()
                            .filter(|v| v.has(x + w / 2, y + h / 2))
                            .count(),
                        1
                    );
                }
                s.act(&format!("purge-note:{copy}")).unwrap();
                assert!(Store::load(&s.root).unwrap().pages[copy].trashed);
                s.act(&format!("untrash:{copy}")).unwrap();
                assert!(!s.store.pages[copy].trashed);
                s.check_bulk().unwrap();
                if std::env::var_os("APPEL_TEST_LINK").is_some() {
                    s.check_link().unwrap();
                }
            });
            // Every page, every visible control: no click may crash the app.
            with(|s| {
                let (report, crashes) = crawl::every_button(s);
                let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("target")
                    .join("clics.txt");
                let _ = std::fs::write(&out, &report);
                assert_eq!(crashes, 0, "{report}");
            });
            PostQuitMessage(0);
        }
        if !cfg!(test) && compact {
            with(|s| switch_view(s, true))
        } else if !cfg!(test) {
            show(main, true)
        }
        let woken = WOKEN.load(std::sync::atomic::Ordering::Relaxed);
        if !cfg!(test) && woken != 0 {
            // Started from the background: an input tap lets the window take the front.
            come_forward();
            SetForegroundWindow(main);
            if let Some(command) = crate::platform::voice::command(woken) {
                queue(command);
            }
        }
        let mut shortcuts = false;
        let mut msg = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            if !inline::key(&msg) {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            while let Some(id) = COMMANDS.with(|q| q.borrow_mut().pop_front()) {
                with(|s| {
                    inline::finish(s);
                    if let Err(e) = s.act(&id) {
                        s.status = format!("{e:#}");
                        message(
                            if IsWindowVisible(main) != 0 {
                                main
                            } else {
                                mini
                            },
                            &s.status,
                        );
                    }
                    if dialog::DARK_MODE.replace(s.store.prefs.dark) != s.store.prefs.dark {
                        frame(main);
                    }
                    if !cfg!(test) && shortcuts != s.rec.is_some() {
                        shortcuts = s.rec.is_some();
                        // Ctrl+Maj+M repère, P image, Espace pause, Fin arrêter.
                        for (id, key) in [(97, 77), (98, 80), (99, 0x20), (100, 0x23)] {
                            if shortcuts {
                                if RegisterHotKey(
                                    main,
                                    id,
                                    MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT,
                                    key,
                                ) == 0
                                {
                                    s.status =
                                        "Raccourci indisponible. Utilisez les boutons de capture."
                                            .into();
                                }
                            } else {
                                UnregisterHotKey(main, id);
                            }
                        }
                    }
                    s.key_focus.clear();
                    redraw(main);
                    redraw(mini);
                });
            }
        }
        tray(main, false);
        KillTimer(main, 1);
        KillTimer(main, 2);
        DestroyWindow(mini);
        DestroyWindow(main);

        Ok(())
    }
}

pub use dialog::confirm_recording;
mod menu;
pub use menu::choose;
