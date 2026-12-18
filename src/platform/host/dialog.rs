use super::*;
use std::cell::Cell;
use windows_sys::Win32::UI::Controls::{DRAWITEMSTRUCT, ODS_FOCUS, ODS_SELECTED};
thread_local! {pub(super) static DARK_MODE:Cell<bool>=const{Cell::new(false)};}
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Single,
    Multi,
    Info,
    Confirm,
    Capture,
    CaptureDetails,
    Purge,
}
impl Kind {
    fn recording(self) -> bool {
        matches!(self, Self::Capture | Self::CaptureDetails)
    }
    fn cautious(self) -> bool {
        matches!(self, Self::Confirm | Self::Purge) || self.recording()
    }
    fn action(self) -> &'static str {
        match self {
            Self::Confirm => "Confirmer",
            Self::Purge => "Supprimer",
            Self::Capture | Self::CaptureDetails => "Démarrer",
            Self::Info => "Fermer",
            Self::Multi => "Enregistrer",
            _ => "Valider",
        }
    }
}
pub fn input(h: HWND, title: &str, value: &str, multi: bool) -> Option<String> {
    modal(
        h,
        title,
        value,
        if multi { Kind::Multi } else { Kind::Single },
    )
}
pub fn confirm(h: HWND, text: &str) -> bool {
    modal(h, "Confirmer cette action", text, Kind::Confirm).is_some()
}
pub fn confirm_delete(h: HWND, text: &str) -> bool {
    modal(h, "Supprimer la sélection ?", text, Kind::Purge).is_some()
}
pub fn confirm_purge(h: HWND, text: &str) -> bool {
    modal(h, "Supprimer définitivement ?", text, Kind::Purge).is_some()
}
pub fn confirm_recording(h: HWND, sources: &str, details: &str) -> bool {
    modal(
        h,
        sources,
        details,
        if details.is_empty() {
            Kind::Capture
        } else {
            Kind::CaptureDetails
        },
    )
    .is_some()
}
pub fn message(h: HWND, text: &str) {
    if h.is_null() {
        unsafe {
            MessageBoxW(
                h,
                wide(text).as_ptr(),
                wide("Appel Studio").as_ptr(),
                MB_ICONINFORMATION,
            );
        }
    } else {
        modal(h, "Informations", text, Kind::Info);
    }
}
/// Footer band under every dialog: the buttons sit on a soft tint, as on a sheet.
const FOOTER: i32 = 72;
fn panel(c: &mut Canvas, title: &str, kind: Kind, focus: bool) {
    let (w, h) = (c.w, c.h);
    c.round(0, 0, w, h, 0, WHITE);
    c.round(0, h - FOOTER, w, FOOTER, 0, PAPER);
    c.round(0, h - FOOTER, w, 1, 0, FAINT);
    if kind.recording() {
        // The record light on a black island disc, like the capture card.
        c.round(22, 20, 42, 42, 21, if c.dark { 0x000000 } else { INK });
        c.round(36, 34, 14, 14, 7, 0xd70015);
        c.txt(78, 16, w - 98, "Démarrer l’enregistrement ?", 20, true, INK);
        c.txt(
            78,
            44,
            w - 98,
            "Les fichiers restent sur cet ordinateur.",
            13,
            false,
            DIM,
        );
        c.round(22, 82, w - 44, 48, 14, PAPER);
        c.symbol("audio", [46, 106], 20, INK);
        c.txt(68, 94, w - 100, title, 15, true, INK);
        c.txt(
            22,
            143,
            w - 44,
            "Vérifie que les participants ont donné leur accord.",
            15,
            false,
            INK,
        );
        if kind == Kind::CaptureDetails {
            c.round(22, 177, w - 44, h - 251, 14, FAINT);
            c.round(23, 178, w - 46, h - 253, 13, PAPER);
        }
        return;
    }
    if matches!(kind, Kind::Purge | Kind::Confirm | Kind::Info) {
        let danger = kind == Kind::Purge;
        // Round badge: red for deletions, neutral otherwise.
        c.round(22, 19, 42, 42, 21, if danger { 0xffeeeb } else { SOFT });
        c.symbol(
            if danger {
                "trash"
            } else if kind == Kind::Info {
                "chat"
            } else {
                "tick"
            },
            [43, 40],
            20,
            if danger { RED } else { INK },
        );
        c.txt(78, 25, w - 98, title, 19, true, INK);
        return;
    }
    let accent = match kind {
        Kind::Info => 0x00689e,
        Kind::Confirm => 0xa74609,
        Kind::Purge => RED,
        _ => PINE,
    };
    c.round(0, 0, w, 57, 0, WHITE);
    c.round(0, 56, w, 1, 0, FAINT);
    c.round(22, 12, 36, 36, 18, accent);
    c.icon(
        [22, 12, 36, 36],
        match kind {
            Kind::Info => '\u{e946}',
            Kind::Confirm | Kind::Purge => '\u{e7ba}',
            _ => '\u{e70f}',
        },
        19,
        WHITE,
    );
    let size = if title.chars().count() > 43 { 14 } else { 17 };
    if size == 17 {
        c.txt(70, 17, w - 90, title, size, true, INK);
    } else {
        c.wrap(70, 9, w - 90, title, size, INK);
    }
    let fh = if kind == Kind::Single { 47 } else { h - 142 };
    c.round(
        22,
        68,
        w - 44,
        fh,
        10,
        if focus {
            theme::text(PINE, c.dark)
        } else if c.dark {
            0x545454
        } else {
            0xd6d6d3
        },
    );
    c.round(24, 70, w - 48, fh - 4, 8, PAPER);
    if focus {
        c.round(28, 68 + fh - 3, w - 56, 3, 1, theme::text(PINE, c.dark));
    }
    if kind == Kind::Multi {
        c.txt(
            22,
            h - 48,
            w - 300,
            "Ctrl + Entrée pour enregistrer",
            13,
            false,
            DIM,
        );
    }
}
fn draw_button(c: &mut Canvas, label: &str, primary: bool, pressed: bool, focused: bool) {
    c.round(0, 0, c.w, c.h, 0, PAPER);
    if pressed {
        c.hover = "button".into()
    }
    if focused {
        c.focus = "button".into()
    }
    c.button(
        "button",
        [0, 0, c.w, c.h],
        label,
        if primary && label == Kind::Purge.action() {
            3
        } else {
            i32::from(primary)
        },
    );
}
pub(crate) fn previews(path: &std::path::Path) -> anyhow::Result<()> {
    menu::previews(path)?;
    for dark in [false, true] {
        let mut c = Canvas::new(520, 208, 1.);
        c.dark = dark;
        panel(&mut c, "Nouvelle tâche", Kind::Single, true);
        c.txt(35, 79, 446, "Préparer le devis pour Sara", 15, false, INK);
        c.button("cancel", [256, 152, 116, 38], "Annuler", 0);
        c.button("ok", [382, 152, 116, 38], "Valider", 1);
        c.png(&path.join(if dark {
            "Dialogue-sombre.png"
        } else {
            "Dialogue-clair.png"
        }))?;
        let mut alert = Canvas::new(520, 278, 1.);
        alert.dark = dark;
        panel(&mut alert, "Supprimer définitivement ?", Kind::Purge, false);
        alert.wrap(24,80,472,"3 notes sélectionnées\n\nSuppression irréversible de la base locale. Les sous-pages non sélectionnées restent dans la corbeille. Les réunions et fichiers sont conservés.",15,INK);
        alert.button("cancel", [256, 222, 116, 38], "Annuler", 0);
        alert.button("ok", [382, 222, 116, 38], "Supprimer", 3);
        alert.png(&path.join(if dark {
            "Alerte-sombre.png"
        } else {
            "Alerte-claire.png"
        }))?;
        for details in [false, true] {
            let h = if details { 312 } else { 248 };
            let mut c = Canvas::new(520, h, 1.);
            c.dark = dark;
            panel(
                &mut c,
                if details {
                    "Microphone  ·  Son du PC"
                } else {
                    "Microphone  ·  Son du PC  ·  Écran principal"
                },
                if details {
                    Kind::CaptureDetails
                } else {
                    Kind::Capture
                },
                false,
            );
            if details {
                c.wrap(
                    35,
                    188,
                    450,
                    "FFmpeg est introuvable. Seul l’audio sera enregistré.",
                    15,
                    INK,
                );
            }
            c.button("cancel", [256, h - 56, 116, 38], "Annuler", 0);
            c.button("ok", [382, h - 56, 116, 38], "Démarrer", 1);
            c.png(&path.join(format!(
                "Confirmation-{}-{}.png",
                if details { "alerte" } else { "capture" },
                if dark { "sombre" } else { "clair" }
            )))?;
        }
    }
    Ok(())
}
fn modal(owner: HWND, title: &str, value: &str, kind: Kind) -> Option<String> {
    let multi = kind == Kind::Multi;
    let readonly = kind == Kind::Info || kind.cautious();
    unsafe {
        let k = GetDpiForWindow(owner).max(96) as f32 / 96.;
        let px = |n: i32| (n as f32 * k).round() as i32;
        let mut rc: RECT = zeroed();
        GetWindowRect(owner, &mut rc);
        let w = px(if multi { 680 } else { 536 });
        let plain = readonly && !kind.recording();
        let measured = if readonly {
            Canvas::new(16, 16, k).measure(438, value, 15)
        } else {
            0
        };
        let h = px(if multi {
            492
        } else if kind.recording() {
            if kind == Kind::Capture {
                286
            } else {
                let mut scratch = Canvas::new(16, 16, k);
                286 + (scratch.measure(422, value, 15) + 36).clamp(64, 150)
            }
        } else if readonly {
            218 + measured.clamp(38, 225)
        } else {
            246
        });
        let mut area: MONITORINFO = zeroed();
        area.cbSize = std::mem::size_of::<MONITORINFO>() as _;
        let mut left = (rc.left + rc.right - w) / 2;
        let mut top = (rc.top + rc.bottom - h) / 2;
        if GetMonitorInfoW(
            MonitorFromWindow(owner, MONITOR_DEFAULTTONEAREST),
            &mut area,
        ) != 0
        {
            let work = area.rcWork;
            left = left.min(work.right - w).max(work.left);
            top = top.min(work.bottom - h).max(work.top);
        }
        let wnd = CreateWindowExW(
            WS_EX_DLGMODALFRAME | (GetWindowLongPtrW(owner, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST),
            wide("AppelStudio.Field").as_ptr(),
            wide("Appel Studio").as_ptr(),
            WS_CAPTION | WS_SYSMENU | WS_CLIPCHILDREN,
            left,
            top,
            w,
            h,
            owner,
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        if wnd.is_null() {
            return None;
        }
        SetWindowLongPtrW(wnd, GWLP_USERDATA, kind as isize);

        frame(wnd);
        GetClientRect(wnd, &mut rc);
        let (w, h) = (rc.right, rc.bottom);
        let child =
            |class: &str, text: &str, x: i32, y: i32, ww: i32, hh: i32, style: u32, id: usize| {
                CreateWindowExW(
                    0,
                    wide(class).as_ptr(),
                    wide(text).as_ptr(),
                    WS_CHILD | WS_VISIBLE | style,
                    x,
                    y,
                    ww,
                    hh,
                    wnd,
                    id as _,
                    GetModuleHandleW(null()),
                    null(),
                )
            };
        let heading = child("STATIC", title, 0, 0, 0, 0, 0, 4);
        ShowWindow(heading, SW_HIDE);
        let font = CreateFontW(
            -px(15),
            0,
            0,
            0,
            400,
            0,
            0,
            0,
            1,
            0,
            0,
            4,
            0,
            wide("Segoe UI").as_ptr(),
        );
        let normalized = value.replace("\r\n", "\n").replace('\n', "\r\n");
        let field = child(
            "EDIT",
            &normalized,
            px(if plain { 24 } else { 35 }),
            px(if kind.recording() { 188 } else { 79 }),
            w - px(if plain { 48 } else { 70 }),
            if kind.recording() {
                (h - px(272)).max(1)
            } else if multi || readonly {
                h - px(164)
            } else {
                px(25)
            },
            WS_TABSTOP
                | if readonly {
                    ES_READONLY as u32
                        | ES_MULTILINE as u32
                        | if measured > if plain { 225 } else { 115 } {
                            WS_VSCROLL
                        } else {
                            0
                        }
                        | ES_AUTOVSCROLL as u32
                } else if multi {
                    ES_MULTILINE as u32 | ES_AUTOVSCROLL as u32 | WS_VSCROLL | ES_WANTRETURN as u32
                } else {
                    ES_AUTOHSCROLL as _
                },
            3,
        );
        if kind == Kind::Capture {
            ShowWindow(field, SW_HIDE);
        }
        let button = |id: usize, label: &str, offset| {
            child(
                "BUTTON",
                label,
                w - px(offset),
                h - px(56),
                px(116),
                px(38),
                BS_OWNERDRAW as u32 | WS_TABSTOP,
                id,
            )
        };
        let ok = button(1, kind.action(), 138);
        let no = if kind != Kind::Info {
            button(2, "Annuler", 264)
        } else {
            null_mut()
        };
        for c in [field, ok, no].into_iter().filter(|c| !c.is_null()) {
            SendMessageW(c, WM_SETFONT, font as usize, 1);
        }
        SendMessageW(field, 0xc5, 2_000_000, 0);
        EnableWindow(owner, 0);
        #[cfg(not(test))]
        appear(wnd, px(10));
        SetFocus(if kind.cautious() {
            no
        } else if readonly {
            ok
        } else {
            field
        });
        SendMessageW(field, EM_SETSEL, 0, if multi || readonly { 0 } else { -1 });
        #[cfg(test)]
        {
            assert!(!field.is_null() && !ok.is_null());
            let dc = GetDC(field);
            SendMessageW(wnd, WM_CTLCOLOREDIT, dc as usize, field as isize);
            assert_ne!(GetTextColor(dc), GetBkColor(dc));
            ReleaseDC(field, dc);
            SendMessageW(wnd, WM_COMMAND, if kind.cautious() { 2 } else { 1 }, 0);
        }
        let mut m: MSG = zeroed();
        let mut accept = false;
        loop {
            if GetMessageW(&mut m, null_mut(), 0, 0) <= 0 {
                PostQuitMessage(0);
                break;
            }
            if m.hwnd == wnd && m.message == WM_CLOSE {
                break;
            }
            if m.message == WM_KEYDOWN {
                if m.wParam == VK_ESCAPE as usize {
                    break;
                }
                if m.wParam == VK_RETURN as usize
                    && (!multi
                        || GetKeyState(VK_CONTROL as i32) < 0
                        || m.hwnd == ok
                        || m.hwnd == no)
                {
                    accept = m.hwnd != no && (!kind.cautious() || m.hwnd == ok);
                    break;
                }
                if m.wParam == 0x41 && GetKeyState(VK_CONTROL as i32) < 0 {
                    SendMessageW(field, EM_SETSEL, 0, -1);
                    continue;
                }
            }
            if m.hwnd == wnd && m.message == WM_APP + 20 {
                accept = m.wParam == 1;
                break;
            }
            if IsDialogMessageW(wnd, &m) == 0 {
                TranslateMessage(&m);
                DispatchMessageW(&m);
            }
            if IsWindow(wnd) == 0 {
                break;
            }
        }
        let result = accept.then(|| {
            let mut text = vec![0; GetWindowTextLengthW(field) as usize + 1];
            let n = GetWindowTextW(field, text.as_mut_ptr(), text.len() as _);
            String::from_utf16_lossy(&text[..n as usize]).replace("\r\n", "\n")
        });
        EnableWindow(owner, 1);
        DestroyWindow(wnd);
        DeleteObject(font);
        #[cfg(not(test))]
        SetForegroundWindow(owner);
        result
    }
}

pub(super) unsafe extern "system" fn askproc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let dark = DARK_MODE.get();
    let kind = match GetWindowLongPtrW(h, GWLP_USERDATA) {
        1 => Kind::Multi,
        2 => Kind::Info,
        3 => Kind::Confirm,
        4 => Kind::Capture,
        5 => Kind::CaptureDetails,
        6 => Kind::Purge,
        _ => Kind::Single,
    };
    let k = GetDpiForWindow(h).max(96) as f32 / 96.;
    match m {
        WM_CTLCOLOREDIT | WM_CTLCOLORSTATIC => {
            let dc = w as HDC;
            let bg = rgb(theme::surface(
                if matches!(kind, Kind::Info | Kind::Confirm | Kind::Purge) {
                    WHITE
                } else {
                    PAPER
                },
                dark,
            ));
            SetBkColor(dc, bg);
            SetTextColor(dc, rgb(theme::text(INK, dark)));
            SetDCBrushColor(dc, bg);
            return GetStockObject(DC_BRUSH) as isize;
        }
        WM_DRAWITEM if l != 0 => {
            let d = &*(l as *const DRAWITEMSTRUCT);
            let mut c = Canvas::new(d.rcItem.right, d.rcItem.bottom, k);
            c.dark = dark;
            let primary = d.CtlID == 1;
            draw_button(
                &mut c,
                if primary { kind.action() } else { "Annuler" },
                primary,
                d.itemState & ODS_SELECTED != 0,
                d.itemState & ODS_FOCUS != 0,
            );
            BitBlt(
                d.hDC,
                0,
                0,
                d.rcItem.right,
                d.rcItem.bottom,
                c.dc,
                0,
                0,
                SRCCOPY,
            );
            return 1;
        }
        WM_PAINT => {
            let mut ps = zeroed();
            let dc = BeginPaint(h, &mut ps);
            let mut r = zeroed();
            GetClientRect(h, &mut r);
            if r.right > 0 && r.bottom > 0 {
                let mut c = Canvas::new(r.right, r.bottom, k);
                c.dark = dark;
                let mut title = [0u16; 512];
                let n = GetWindowTextW(GetDlgItem(h, 4), title.as_mut_ptr(), 512);
                panel(
                    &mut c,
                    &String::from_utf16_lossy(&title[..n as usize]),
                    kind,
                    GetFocus() == GetDlgItem(h, 3),
                );
                BitBlt(dc, 0, 0, r.right, r.bottom, c.dc, 0, 0, SRCCOPY);
            }
            EndPaint(h, &ps);
            return 0;
        }
        WM_ERASEBKGND => return 1,
        WM_COMMAND if w & 0xffff == 3 => {
            InvalidateRect(h, null(), 0);
            return 0;
        }
        _ => (),
    }
    if m == WM_COMMAND && [1, 2].contains(&(w & 0xffff)) {
        PostMessageW(h, WM_APP + 20, w & 0xffff, 0);
        return 0;
    }
    if m == WM_CLOSE {
        PostMessageW(h, WM_APP + 20, 2, 0);
        return 0;
    }
    DefWindowProcW(h, m, w, l)
}
/// Shows a dialog as macOS does: it fades in while rising 10 px, in 180 ms.
#[cfg(not(test))]
unsafe fn appear(wnd: HWND, rise: i32) {
    let mut rc: RECT = zeroed();
    GetWindowRect(wnd, &mut rc);
    let style = GetWindowLongPtrW(wnd, GWL_EXSTYLE);
    SetWindowLongPtrW(wnd, GWL_EXSTYLE, style | WS_EX_LAYERED as isize);
    SetLayeredWindowAttributes(wnd, 0, 0, LWA_ALPHA);
    SetWindowPos(
        wnd,
        null_mut(),
        rc.left,
        rc.top + rise,
        0,
        0,
        SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
    );
    ShowWindow(wnd, SW_SHOW);
    UpdateWindow(wnd);
    let start = std::time::Instant::now();
    loop {
        let t = (start.elapsed().as_secs_f32() / 0.18).min(1.);
        let e = 1. - (1. - t).powi(3);
        SetLayeredWindowAttributes(wnd, 0, (e * 255.) as u8, LWA_ALPHA);
        let y = rc.top + ((1. - e) * rise as f32).round() as i32;
        SetWindowPos(
            wnd,
            null_mut(),
            rc.left,
            y,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
        if t >= 1. {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(12));
    }
    // Back to a normal window: the text field and the buttons draw as before.
    SetWindowLongPtrW(wnd, GWL_EXSTYLE, style);
    RedrawWindow(
        wnd,
        null(),
        null_mut(),
        RDW_INVALIDATE | RDW_ALLCHILDREN | RDW_FRAME | RDW_UPDATENOW,
    );
}
