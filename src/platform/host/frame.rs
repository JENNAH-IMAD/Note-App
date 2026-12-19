//! The tab strip occupies the caption. Windows still owns move, size and maximize.
use super::*;

pub(super) unsafe fn adjust(h: HWND, l: LPARAM) -> LRESULT {
    if IsZoomed(h) != 0 && l != 0 {
        // NCCALCSIZE_PARAMS starts with the proposed RECT. For wParam=0 this is a RECT.
        let r = &mut *(l as *mut RECT);
        let mut mi = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(MonitorFromRect(r, MONITOR_DEFAULTTONEAREST), &mut mi) != 0 {
            r.left = r.left.max(mi.rcWork.left);
            r.top = r.top.max(mi.rcWork.top);
            r.right = r.right.min(mi.rcWork.right);
            r.bottom = r.bottom.min(mi.rcWork.bottom);
        }
    }
    0
}
pub(super) unsafe fn region(h: HWND, mut pt: POINT, scale: f32) -> LRESULT {
    let mut bounds = RECT::default();
    GetClientRect(h, &mut bounds);
    ScreenToClient(h, &mut pt);
    let x = (pt.x as f32 / scale) as i32;
    let y = (pt.y as f32 / scale) as i32;
    if IsZoomed(h) == 0 {
        let edge = (5. * scale).ceil() as i32;
        let left = pt.x < edge;
        let right = pt.x >= bounds.right - edge;
        if pt.y < edge {
            return if left {
                HTTOPLEFT
            } else if right {
                HTTOPRIGHT
            } else {
                HTTOP
            } as isize;
        }
        if pt.y >= bounds.bottom - edge {
            return if left {
                HTBOTTOMLEFT
            } else if right {
                HTBOTTOMRIGHT
            } else {
                HTBOTTOM
            } as isize;
        }
        if left {
            return HTLEFT as isize;
        }
        if right {
            return HTRIGHT as isize;
        }
    }
    let mut client = y >= crate::presentation::paint::BAR;
    if !client {
        with(|s| client = s.hits.iter().any(|r| r.has(x, y)));
    }
    if client {
        HTCLIENT as isize
    } else {
        HTCAPTION as isize
    }
}
pub(crate) fn caption_action(h: HWND, action: &str) {
    unsafe {
        let cmd = if action == "min" {
            SC_MINIMIZE
        } else if IsZoomed(h) != 0 {
            SC_RESTORE
        } else {
            SC_MAXIMIZE
        };
        PostMessageW(h, WM_SYSCOMMAND, cmd as usize, 0);
    }
}
