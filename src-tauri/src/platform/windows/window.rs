use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{SC_KEYMENU, WM_SYSCOMMAND};

const SUBCLASS_ID: usize = 1;
const SYSCOMMAND_MASK: usize = 0xFFF0;

pub(crate) fn suppress_system_menu(hwnd: HWND) {
    if !unsafe { SetWindowSubclass(hwnd, Some(without_key_menu), SUBCLASS_ID, 0) }.as_bool() {
        eprintln!("window setup: could not subclass the launcher window");
    }
}

unsafe extern "system" fn without_key_menu(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _data: usize,
) -> LRESULT {
    if msg == WM_SYSCOMMAND && wparam.0 & SYSCOMMAND_MASK == SC_KEYMENU as usize {
        return LRESULT(0);
    }
    DefSubclassProc(hwnd, msg, wparam, lparam)
}
