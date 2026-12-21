//! A single native, borderless text field over the active document block.
//! Native selection, undo, IME and clipboard stay in the Windows edit control.
use super::*;
use crate::{Block, Page};
use std::time::{Duration, Instant};
use windows_sys::Win32::UI::Controls::{EM_GETSEL, EM_SETMARGINS};

struct Editor {
    hwnd: HWND,
    font: HFONT,
    doc: usize,
    id: String,
    dirty: Option<Instant>,
}
thread_local! {static FIELD:RefCell<Option<Editor>>=const{RefCell::new(None)};}
fn index(id: &str) -> Option<usize> {
    id.strip_prefix("block:")?.parse().ok()
}
pub(super) fn handle() -> HWND {
    FIELD.with_borrow(|f| f.as_ref().map_or(null_mut(), |e| e.hwnd))
}
pub(super) fn flush(s: &mut Studio, force: bool) {
    let due = FIELD.with_borrow(|f| {
        f.as_ref()
            .and_then(|e| e.dirty)
            .is_some_and(|at| force || at.elapsed() >= Duration::from_millis(650))
    });
    if !due {
        return;
    }
    match s.save() {
        Ok(()) => {
            FIELD.with_borrow_mut(|f| {
                if let Some(e) = f {
                    e.dirty = None;
                }
            });
            if force {
                s.ui_sound("10-note-modifier");
            }
        }
        Err(err) => {
            s.status = format!("Échec de sauvegarde · {err:#}");
            redraw(s.main);
        }
    }
}
pub(super) unsafe fn finish(s: &mut Studio) {
    if !handle().is_null() {
        changed(s, handle());
    }
    flush(s, true);
    let field = FIELD.with_borrow_mut(Option::take);
    if let Some(e) = field {
        if GetFocus() == e.hwnd {
            SetFocus(s.main);
        }
        DestroyWindow(e.hwnd);
        DeleteObject(e.font);
        redraw(s.main);
    }
}
pub(super) unsafe fn changed(s: &mut Studio, wnd: HWND) {
    if handle() != wnd || wnd.is_null() {
        return;
    }
    let mut value = vec![0u16; GetWindowTextLengthW(wnd) as usize + 1];
    let n = GetWindowTextW(wnd, value.as_mut_ptr(), value.len() as i32);
    let text = String::from_utf16_lossy(&value[..n as usize]).replace("\r\n", "\n");
    FIELD.with_borrow_mut(|field| {
        let Some(e) = field else { return };
        if e.id == "chat" {
            if s.talk.draft != text {
                s.talk.draft = text;
            }
        } else if e.id == "lookup" {
            // The in-memory title and transcript match updates at once. The SQLite
            // full-text query is deferred to the main timer, off the keystroke path.
            if text.trim().is_empty() {
                s.search_hits.clear();
                s.search_due = None;
            } else {
                s.search_due = Some(std::time::Instant::now());
            }
            s.search = text;
            s.scroll = 0;
        } else if let Some(doc) = s.store.pages.get_mut(e.doc) {
            if e.id == "session:body" {
                let Some(room) = doc.session.as_mut() else {
                    return;
                };
                if room.notes == text {
                    return;
                }
                room.notes = text;
            } else if e.id == "title" {
                if doc.title == text {
                    return;
                }
                doc.title = text;
            } else if let Some(b) = index(&e.id).and_then(|i| doc.blocks.get_mut(i)) {
                if b.text == text {
                    return;
                }
                b.text = text;
            }
            doc.touch();
            e.dirty = Some(Instant::now());
        }
    });
    redraw(s.main);
}

pub(super) unsafe fn layout(s: &mut Studio, k: f32) {
    let px = |n: i32| (n as f32 * k).round() as i32;
    let active = FIELD.with_borrow(|f| f.as_ref().map(|e| (e.id.clone(), e.doc, e.hwnd)));
    if let Some((id, doc, h)) = active {
        let valid = if id == "lookup" {
            s.page == Page::Search
        } else if id == "chat" {
            s.page == Page::Chat && s.talk.mic.is_none() && !s.talk.hearing
        } else {
            s.page == Page::Document && s.doc == doc
        };
        if let Some(hit) = s.hits.iter().find(|r| valid && r.id == id) {
            let [x, y, w, height] = hit.r;
            SetWindowPos(
                h,
                null_mut(),
                px(x),
                px(y),
                px(w),
                px(height),
                SWP_NOACTIVATE | SWP_NOZORDER,
            );
        } else {
            finish(s);
        }
    }
    let Some(id) = s.pending_edit.take() else {
        return;
    };
    finish(s);
    if let Some(y) = s.pending_y.take() {
        let mut bounds = RECT::default();
        GetClientRect(s.main, &mut bounds);
        let end = (bounds.bottom as f32 / k) as i32 - 97;
        if y > end && s.scroll < s.max_scroll {
            s.scroll = (s.scroll + y - end + 55).min(s.max_scroll);
            s.pending_edit = Some(id);
            redraw(s.main);
            return;
        }
    }
    let Some(hit) = s.hits.iter().find(|r| r.id == id) else {
        return;
    };
    let [x, y, w, height] = hit.r;
    let (text, size, multi) = if id == "lookup" {
        (&s.search, 16, false)
    } else if id == "chat" {
        (&s.talk.draft, 16, false)
    } else if let Some(doc) = s.store.pages.get(s.doc) {
        if id == "session:body" {
            let Some(room) = doc.session.as_ref() else {
                return;
            };
            (&room.notes, 16, true)
        } else if id == "title" {
            (
                &doc.title,
                if doc.session.is_some() { 28 } else { 38 },
                false,
            )
        } else if let Some(b) = index(&id).and_then(|i| doc.blocks.get(i)) {
            (&b.text, b.kind.size(), true)
        } else {
            return;
        }
    } else {
        return;
    };
    let style = if multi {
        ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN
    } else {
        ES_AUTOHSCROLL
    };
    let value = text.replace('\n', "\r\n");
    let field = CreateWindowExW(
        0,
        wide("EDIT").as_ptr(),
        wide(&value).as_ptr(),
        WS_CHILD | style as u32,
        px(x),
        px(y),
        px(w),
        px(height),
        s.main,
        81 as HMENU,
        GetModuleHandleW(null()),
        null(),
    );
    if field.is_null() {
        s.status = "Éditeur indisponible".into();
        return;
    }
    let font = CreateFontW(
        -px(size),
        0,
        0,
        0,
        if size > 18 { 700 } else { 400 },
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
    SendMessageW(field, WM_SETFONT, font as usize, 0);
    SendMessageW(field, EM_SETMARGINS, 3, 0);
    SendMessageW(field, 0xc5, 2_000_000, 0);
    let len = GetWindowTextLengthW(field);
    SendMessageW(field, EM_SETSEL, len as usize, len as isize);
    FIELD.with_borrow_mut(|f| {
        *f = Some(Editor {
            hwnd: field,
            font,
            doc: s.doc,
            id,
            dirty: None,
        })
    });
    ShowWindow(field, SW_SHOW);
    SetFocus(field);
    let mut p = POINT::default();
    GetCursorPos(&mut p);
    ScreenToClient(field, &mut p);
    if p.x >= 0 && p.x < px(w) && p.y >= 0 && p.y < px(height) {
        let pos = (p.x | (p.y << 16)) as isize;
        SendMessageW(field, WM_LBUTTONDOWN, 1, pos);
        SendMessageW(field, WM_LBUTTONUP, 0, pos);
    }
}

pub(super) unsafe fn key(msg: &MSG) -> bool {
    if msg.hwnd.is_null() || msg.hwnd != handle() {
        return false;
    }
    let key = msg.wParam as u16;
    let slash = msg.message == WM_CHAR && key == 47 && GetWindowTextLengthW(msg.hwnd) == 0;
    if msg.message != WM_KEYDOWN && !slash {
        return false;
    }
    let ctrl = GetKeyState(VK_CONTROL as i32) < 0;
    if ctrl && matches!(key, 84 | 87 | VK_TAB) {
        with(|s| {
            finish(s);
            queue(match key {
                84 => "desk:plus".into(),
                87 => format!("desk:close:{}", s.desktop.active),
                _ => "desk:next".into(),
            });
        });
        return true;
    }
    if ctrl && key == 76 && GetKeyState(VK_SHIFT as i32) < 0 {
        with(|s| finish(s));
        queue("theme".into());
        return true;
    }
    if ctrl && key == 65 {
        SendMessageW(msg.hwnd, EM_SETSEL, 0, -1);
        return true;
    }
    let Some(id) = FIELD.with_borrow(|f| f.as_ref().map(|e| e.id.clone())) else {
        return false;
    };
    let block = index(&id);
    if slash && block.is_none() {
        return false;
    }
    if ctrl && matches!(key, 75 | 77 | 78 | 83) {
        with(|s| finish(s));
        if key != 83 {
            queue(
                match key {
                    75 => "search",
                    77 => "mini",
                    _ => "new-page",
                }
                .into(),
            );
        }
        return true;
    }
    let remove =
        key == VK_BACK && block.is_some_and(|i| i > 0) && GetWindowTextLengthW(msg.hwnd) == 0;
    if !slash && !remove && key != VK_ESCAPE && key != VK_RETURN && key != VK_TAB {
        return false;
    }
    if id == "session:body" && key == VK_RETURN && !ctrl {
        return false;
    }
    if key == VK_RETURN && GetKeyState(VK_SHIFT as i32) < 0 && block.is_some() {
        return false;
    }
    let mut start = 0u32;
    let mut end = 0u32;
    SendMessageW(
        msg.hwnd,
        EM_GETSEL,
        &mut start as *mut _ as usize,
        &mut end as *mut _ as isize,
    );
    with(|s| {
        finish(s);
        if id == "chat" && key == VK_RETURN && !ctrl {
            queue("chat-send".into());
            return;
        }
        if key == VK_ESCAPE || ctrl || id == "lookup" {
            return;
        }
        if id == "title" {
            let doc = &mut s.store.pages[s.doc];
            if doc.session.is_some() {
                s.transcript_view = false;
                s.pending_edit = Some("session:body".into());
                return;
            }
            let i = doc
                .blocks
                .iter()
                .position(|b| b.kind != crate::Kind::Rule)
                .unwrap_or_else(|| {
                    doc.blocks.push(Block::default());
                    doc.blocks.len() - 1
                });
            s.pending_edit = Some(format!("block:{i}"));
            return;
        }
        let Some(i) = block else { return };
        if slash {
            queue(format!("slash:{i}"));
            return;
        }
        let blocks = &mut s.store.pages[s.doc].blocks;
        if remove {
            if blocks[i - 1].kind != crate::Kind::Rule {
                blocks.remove(i);
                s.pending_edit = Some(format!("block:{}", i - 1));
            }
        } else if blocks[i].text.is_empty() && blocks[i].kind.following() != crate::Kind::Text {
            blocks[i].kind = crate::Kind::Text;
            s.pending_edit = Some(id);
        } else {
            let b = &mut blocks[i];
            let units: Vec<_> = b.text.replace('\n', "\r\n").encode_utf16().collect();
            let tail = String::from_utf16_lossy(&units[(end as usize).min(units.len())..])
                .replace("\r\n", "\n");
            b.text = String::from_utf16_lossy(&units[..(start as usize).min(units.len())])
                .replace("\r\n", "\n");
            let next = Block::new(b.kind.following(), &tail);
            blocks.insert(i + 1, next);
            s.pending_edit = Some(format!("block:{}", i + 1));
        }
        s.store.pages[s.doc].touch();
        if let Err(e) = s.save() {
            s.status = format!("Échec de sauvegarde · {e:#}");
        }
    });
    true
}

#[cfg(test)]
pub(super) unsafe fn check_editor(main: HWND) {
    with(|s| s.act("new-page").unwrap());
    let edit = |text: &str, key: u16| {
        SendMessageW(main, WM_PAINT, 0, 0);
        let h = handle();
        assert!(!h.is_null(), "Éditeur absent");
        SendMessageW(
            h,
            windows_sys::Win32::UI::Controls::EM_REPLACESEL,
            1,
            wide(text).as_ptr() as isize,
        );
        with(|s| {
            if let Some(i) = FIELD.with_borrow(|f| f.as_ref().and_then(|f| index(&f.id))) {
                assert_eq!(s.store.pages[s.doc].blocks[i].text, text);
            }
        });
        let n = GetWindowTextLengthW(h);
        SendMessageW(h, EM_SETSEL, n as usize, n as isize);
        assert!(self::key(&MSG {
            hwnd: h,
            message: WM_KEYDOWN,
            wParam: key as usize,
            ..Default::default()
        }));
    };
    edit("Projet", VK_RETURN);
    edit("Notes du jour", VK_RETURN);
    edit("متابعة", VK_ESCAPE);
    with(|s| {
        let saved = crate::Store::load(&s.root).unwrap();
        let d = &saved.pages[s.doc];
        assert_eq!(d.title, "Projet");
        assert_eq!(d.blocks[0].text, "Notes du jour");
        assert_eq!(d.blocks[1].text, "متابعة");
        s.act("move-block:1:0").unwrap();
        assert_eq!(s.store.pages[s.doc].blocks[0].text, "متابعة");
        s.act("favorite").unwrap();
        s.act("width").unwrap();
        let doc = s.doc;
        s.add_to_page("Test de lien", "", None, Some(doc)).unwrap();
        let linked = s.store.meetings[0].id.clone();
        s.add("Autre réunion", "", None).unwrap();
        assert_eq!(
            crate::Store::load(&s.root).unwrap().pages[doc].meetings,
            vec![linked]
        );
        s.act(&format!("doc:{doc}")).unwrap();
        s.act("subpage").unwrap();
        assert!(s.store.pages[s.doc].parent.is_some());
        s.act("search").unwrap();
    });
    edit("Notes du jour", VK_ESCAPE);
    with(|s| {
        assert_eq!(s.search, "Notes du jour");
        s.act("session:new").unwrap();
        s.act("session:body").unwrap();
    });
    edit("Projet\r\nProchaine étape", VK_ESCAPE);
    with(|s| {
        let id = s.doc;
        let saved = crate::Store::load(&s.root).unwrap();
        assert_eq!(
            saved.pages[id].session.as_ref().unwrap().notes,
            "Projet\nProchaine étape"
        );
        s.act("session:transcript").unwrap();
        assert!(s.transcript_view);
        let initial = s.desktop.active;
        s.act("desk:plus").unwrap();
        s.act("session:new").unwrap();
        assert!(s.session_sources("").unwrap().is_empty());
        s.act(&format!("desk:open:{initial}")).unwrap();
        assert!(s.in_session() && s.doc == id);
        s.add_to_page("Test", "Devis validé", None, Some(id))
            .unwrap();
        s.act(&format!("doc:{id}")).unwrap();
        s.processing_doc = Some(id);
        assert_eq!(s.session_text(), "Devis validé");
        let sources = s.session_sources("").unwrap();
        assert!(sources.contains("Devis validé") && sources.contains("Prochaine étape"));
        assert!(!sources.contains("Autre réunion"));
        s.processing_doc = None;
        s.act("page:dashboard").unwrap();
        s.act("desk:back").unwrap();
        assert!(s.in_session() && s.doc == id);
        s.act("desk:forward").unwrap();
        assert!(s.page == Page::Dashboard);
    });
}
