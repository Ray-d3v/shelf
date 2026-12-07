#[cfg(windows)]
#[allow(unsafe_code)]
mod imp {
    use std::mem::size_of;
    use std::ptr::{null, null_mut};
    use std::time::{Duration, Instant};

    use rune::{Align, AppHandle, DisplayTarget, OverlayPlacement, ScreenEdge};
    use windows_sys::Win32::Foundation::{POINT, RECT};
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint,
    };
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CURSORINFO, FindWindowW, GUI_INMOVESIZE, GUITHREADINFO, GetCursorInfo, GetCursorPos,
        GetGUIThreadInfo, IDC_IBEAM, IsWindowVisible, LoadCursorW,
    };

    use crate::model::State;

    const POLL_INTERVAL: Duration = Duration::from_millis(25);
    const OLE_DRAG_THRESHOLD_PX: i32 = 8;
    const EDGE_DRAG_THRESHOLD_PX: i32 = 24;
    const EDGE_ZONE_PX: i32 = 28;
    const HIDE_GRACE: Duration = Duration::from_millis(320);

    fn encode_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn is_lbutton_down() -> bool {
        // SAFETY: Win32 query of current async mouse button state; no pointers or shared state.
        unsafe { (GetAsyncKeyState(VK_LBUTTON as i32) as u16 & 0x8000) != 0 }
    }

    fn cursor_pos() -> Option<POINT> {
        let mut pt = POINT { x: 0, y: 0 };
        // SAFETY: `pt` is a valid writable `POINT` struct.
        let ok = unsafe { GetCursorPos(&mut pt) };
        if ok != 0 { Some(pt) } else { None }
    }

    fn is_in_move_or_size() -> bool {
        let mut info = GUITHREADINFO {
            cbSize: size_of::<GUITHREADINFO>() as u32,
            ..unsafe { std::mem::zeroed() }
        };
        // SAFETY: `info.cbSize` is initialized to the exact struct size.
        let ok = unsafe { GetGUIThreadInfo(0, &mut info) };
        ok != 0 && (info.flags & GUI_INMOVESIZE) != 0
    }

    /// Detects active Windows Shell / OLE drag-and-drop image window (`SysDragImage`).
    fn is_ole_drag_image_visible(class_wide: &[u16]) -> bool {
        // SAFETY: `class_wide` is NUL-terminated UTF-16.
        let hwnd = unsafe { FindWindowW(class_wide.as_ptr(), null()) };
        !hwnd.is_null() && unsafe { IsWindowVisible(hwnd) != 0 }
    }

    fn is_ibeam_cursor() -> bool {
        let mut ci = CURSORINFO {
            cbSize: size_of::<CURSORINFO>() as u32,
            flags: 0,
            hCursor: null_mut(),
            ptScreenPos: POINT { x: 0, y: 0 },
        };
        // SAFETY: `ci.cbSize` is initialized to the exact struct size.
        if unsafe { GetCursorInfo(&mut ci) } == 0 {
            return false;
        }
        // SAFETY: Loading standard system cursor ID with null instance handle.
        let ibeam = unsafe { LoadCursorW(null_mut(), IDC_IBEAM) };
        !ibeam.is_null() && ci.hCursor == ibeam
    }

    fn monitor_work_area(pt: POINT) -> Option<RECT> {
        // SAFETY: `MonitorFromPoint` takes a value `POINT` and flag.
        let mon = unsafe { MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST) };
        if mon.is_null() {
            return None;
        }
        let mut mi = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            rcMonitor: RECT { left: 0, top: 0, right: 0, bottom: 0 },
            rcWork: RECT { left: 0, top: 0, right: 0, bottom: 0 },
            dwFlags: 0,
        };
        // SAFETY: `mi.cbSize` is initialized to the exact struct size.
        if unsafe { GetMonitorInfoW(mon, &mut mi) } != 0 {
            Some(mi.rcWork)
        } else {
            None
        }
    }

    fn edge_for_cursor(pt: POINT, rect: RECT) -> Option<ScreenEdge> {
        if pt.x >= rect.right - EDGE_ZONE_PX {
            Some(ScreenEdge::Right)
        } else if pt.x <= rect.left + EDGE_ZONE_PX {
            Some(ScreenEdge::Left)
        } else {
            None
        }
    }

    fn nearest_edge(pt: POINT, rect: RECT) -> ScreenEdge {
        let mid_x = rect.left + (rect.right - rect.left) / 2;
        if pt.x < mid_x {
            ScreenEdge::Left
        } else {
            ScreenEdge::Right
        }
    }

    pub fn spawn(handle: AppHandle<State>) {
        std::thread::spawn(move || {
            let sys_drag_class = encode_wide("SysDragImage");
            let mut was_down = false;
            let mut down_pos = POINT { x: 0, y: 0 };
            let mut started_while_visible = false;
            let mut revealed_by_drag = false;
            let mut pending_hide_at: Option<Instant> = None;

            loop {
                std::thread::sleep(POLL_INTERVAL);

                let is_down = is_lbutton_down();
                let Some(pt) = cursor_pos() else {
                    continue;
                };

                if is_down && !was_down {
                    down_pos = pt;
                    started_while_visible = handle.is_visible();
                    revealed_by_drag = false;
                    pending_hide_at = None;
                } else if is_down && !revealed_by_drag && !started_while_visible {
                    let dx = (pt.x - down_pos.x).abs();
                    let dy = (pt.y - down_pos.y).abs();
                    let moved = dx.max(dy);

                    if moved >= OLE_DRAG_THRESHOLD_PX && !is_in_move_or_size() {
                        let ole_drag = is_ole_drag_image_visible(&sys_drag_class);
                        let edge_trigger = if moved >= EDGE_DRAG_THRESHOLD_PX && !is_ibeam_cursor()
                        {
                            monitor_work_area(pt).and_then(|r| edge_for_cursor(pt, r))
                        } else {
                            None
                        };

                        if ole_drag || edge_trigger.is_some() {
                            let edge = edge_trigger.unwrap_or_else(|| {
                                monitor_work_area(pt)
                                    .map(|r| nearest_edge(pt, r))
                                    .unwrap_or(ScreenEdge::Right)
                            });
                            handle.place(
                                DisplayTarget::UnderPointer,
                                OverlayPlacement::Edge {
                                    edge,
                                    margin: 8.0,
                                    align: Align::Center,
                                    inset: 0.0,
                                },
                            );
                            handle.show();
                            revealed_by_drag = true;
                        }
                    }
                } else if !is_down && was_down && revealed_by_drag {
                    pending_hide_at = Some(Instant::now() + HIDE_GRACE);
                    revealed_by_drag = false;
                }

                if let Some(deadline) = pending_hide_at
                    && Instant::now() >= deadline
                {
                    pending_hide_at = None;
                    let h = handle.clone();
                    handle.update(move |s, _| {
                        if s.should_auto_hide() {
                            h.hide();
                        }
                    });
                }

                was_down = is_down;
            }
        });
    }
}

#[cfg(not(windows))]
mod imp {
    use rune::AppHandle;
    use crate::model::State;

    pub fn spawn(_handle: AppHandle<State>) {}
}

pub use imp::spawn;
