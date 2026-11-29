use crate::snap::{target, Action, Rect};
use windows::core::BOOL;
use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS};
use windows::Win32::Graphics::Gdi::{EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetShellWindow, GetWindowRect, IsZoomed, SetWindowPos, ShowWindow, SWP_NOACTIVATE,
    SWP_NOZORDER, SW_RESTORE,
};

pub(super) fn place(action: Action) -> Result<(), String> {
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.is_invalid() || hwnd == unsafe { GetShellWindow() } {
        return Err("no window is focused".into());
    }
    unsafe {
        if IsZoomed(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
    }
    let outer = window_rect(hwnd)?;
    let visible = visible_rect(hwnd).unwrap_or(outer);
    let Some(to) = target(action, visible, &work_areas()) else { return Ok(()) };
    let to = with_invisible_borders(to, outer, visible);
    for _ in 0..2 {
        unsafe { SetWindowPos(hwnd, None, to.x, to.y, to.w, to.h, SWP_NOZORDER | SWP_NOACTIVATE) }
            .map_err(|e| format!("could not move the window: {e}"))?;
    }
    Ok(())
}

fn rect(r: RECT) -> Rect {
    Rect { x: r.left, y: r.top, w: r.right - r.left, h: r.bottom - r.top }
}

fn window_rect(hwnd: HWND) -> Result<Rect, String> {
    let mut r = RECT::default();
    unsafe { GetWindowRect(hwnd, &mut r) }.map_err(|e| format!("could not read the window geometry: {e}"))?;
    Ok(rect(r))
}

fn visible_rect(hwnd: HWND) -> Option<Rect> {
    let mut r = RECT::default();
    unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            &mut r as *mut RECT as *mut _,
            size_of::<RECT>() as u32,
        )
    }
    .ok()?;
    Some(rect(r))
}

fn with_invisible_borders(to: Rect, outer: Rect, visible: Rect) -> Rect {
    let (left, top) = (visible.x - outer.x, visible.y - outer.y);
    let right = (outer.x + outer.w) - (visible.x + visible.w);
    let bottom = (outer.y + outer.h) - (visible.y + visible.h);
    Rect { x: to.x - left, y: to.y - top, w: to.w + left + right, h: to.h + top + bottom }
}

fn work_areas() -> Vec<Rect> {
    unsafe extern "system" fn collect(monitor: HMONITOR, _: HDC, _: *mut RECT, out: LPARAM) -> BOOL {
        let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        if GetMonitorInfoW(monitor, &mut info).as_bool() {
            (*(out.0 as *mut Vec<Rect>)).push(rect(info.rcWork));
        }
        true.into()
    }
    let mut areas: Vec<Rect> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(collect), LPARAM(&mut areas as *mut Vec<Rect> as isize));
    }
    areas.sort_by_key(|a| (a.x, a.y));
    areas
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invisible_resize_borders_stay_outside_the_target() {
        let outer = Rect { x: 93, y: 100, w: 814, h: 607 };
        let visible = Rect { x: 100, y: 100, w: 800, h: 600 };
        let to = Rect { x: 0, y: 0, w: 960, h: 1040 };
        assert_eq!(with_invisible_borders(to, outer, visible), Rect { x: -7, y: 0, w: 974, h: 1047 });
    }

    #[test]
    fn every_monitor_has_a_work_area() {
        let areas = work_areas();
        assert!(!areas.is_empty());
        assert!(areas.iter().all(|a| a.w > 0 && a.h > 0));
    }
}
