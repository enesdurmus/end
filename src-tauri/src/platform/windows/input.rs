use super::process::{exe_stem, process_id};
use std::ffi::c_void;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP,
    VIRTUAL_KEY, VK_CONTROL, VK_INSERT, VK_SHIFT, VK_V,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, IsIconic, IsWindow, SetForegroundWindow, ShowWindow, SW_RESTORE,
};

const TERMINALS: [&str; 13] = [
    "alacritty",
    "cmd",
    "hyper",
    "kitty",
    "mintty",
    "openconsole",
    "powershell",
    "pwsh",
    "rio",
    "tabby",
    "warp",
    "wezterm-gui",
    "windowsterminal",
];

#[derive(Clone, Copy, PartialEq, Debug)]
struct Chord {
    modifier: VIRTUAL_KEY,
    key: VIRTUAL_KEY,
    extended: bool,
}

const CTRL_V: Chord = Chord { modifier: VK_CONTROL, key: VK_V, extended: false };
const SHIFT_INSERT: Chord = Chord { modifier: VK_SHIFT, key: VK_INSERT, extended: true };

pub(super) fn foreground_window_of_another_process() -> Option<String> {
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.is_invalid() || process_id(hwnd)? == std::process::id() {
        return None;
    }
    Some(window_id(hwnd))
}

pub(super) fn window_from_id(id: &str) -> Option<HWND> {
    id.parse::<isize>().ok().map(|v| HWND(v as *mut c_void)).filter(|h| !h.is_invalid())
}

fn window_id(hwnd: HWND) -> String {
    (hwnd.0 as isize).to_string()
}

pub(super) fn restore_focus(prev: Option<String>) {
    if let Some(hwnd) = prev.as_deref().and_then(window_from_id) {
        activate(hwnd);
    }
}

pub(super) fn paste(prev: Option<String>) {
    let Some(hwnd) = prev.as_deref().and_then(window_from_id) else { return };
    if activate(hwnd) {
        send(paste_chord(exe_stem(hwnd).as_deref()));
    }
}

fn paste_chord(exe: Option<&str>) -> Chord {
    match exe {
        Some(exe) if TERMINALS.contains(&exe.to_ascii_lowercase().as_str()) => SHIFT_INSERT,
        _ => CTRL_V,
    }
}

fn activate(hwnd: HWND) -> bool {
    unsafe {
        if !IsWindow(Some(hwnd)).as_bool() {
            return false;
        }
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        SetForegroundWindow(hwnd).as_bool()
    }
}

fn send(chord: Chord) {
    let inputs = [
        key(chord.modifier, false, false),
        key(chord.key, chord.extended, false),
        key(chord.key, chord.extended, true),
        key(chord.modifier, false, true),
    ];
    let sent = unsafe { SendInput(&inputs, size_of::<INPUT>() as i32) };
    if sent as usize != inputs.len() {
        eprintln!("paste: SendInput delivered {sent} of {} key events", inputs.len());
    }
}

fn key(vk: VIRTUAL_KEY, extended: bool, up: bool) -> INPUT {
    let mut flags = KEYBD_EVENT_FLAGS(0);
    if extended {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    if up {
        flags |= KEYEVENTF_KEYUP;
    }
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, dwFlags: flags, ..Default::default() } },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_ids_round_trip() {
        let hwnd = HWND(0x1234 as *mut c_void);
        assert_eq!(window_from_id(&window_id(hwnd)), Some(hwnd));
    }

    #[test]
    fn garbage_is_not_a_window() {
        assert_eq!(window_from_id(""), None);
        assert_eq!(window_from_id("0"), None);
        assert_eq!(window_from_id("not-a-handle"), None);
    }

    #[test]
    fn terminals_paste_with_shift_insert() {
        assert_eq!(paste_chord(Some("wezterm-gui")), SHIFT_INSERT);
        assert_eq!(paste_chord(Some("WindowsTerminal")), SHIFT_INSERT);
    }

    #[test]
    fn everything_else_pastes_with_ctrl_v() {
        assert_eq!(paste_chord(Some("chrome")), CTRL_V);
        assert_eq!(paste_chord(None), CTRL_V);
    }

    #[test]
    fn terminal_names_are_lowercase_and_sorted() {
        assert!(TERMINALS.iter().all(|t| *t == t.to_ascii_lowercase()));
        assert!(TERMINALS.is_sorted());
    }
}
