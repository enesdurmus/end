use windows::core::{Interface, HSTRING, PCWSTR};
use windows::Win32::System::Com::{CoInitializeEx, CoTaskMemFree, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Shell::{
    IEnumShellItems, IShellItem, SHCreateItemFromParsingName, ShellExecuteW, BHID_EnumItems, SIGDN,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

const SHELL_EXECUTE_OK: isize = 32;

pub(super) fn com_init() {
    thread_local! {
        static COM: () = unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        };
    }
    COM.with(|_| ());
}

pub(super) fn open(target: &str) -> Result<(), String> {
    com_init();
    let code = unsafe {
        ShellExecuteW(None, PCWSTR::null(), &HSTRING::from(target), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL)
    };
    if code.0 as isize > SHELL_EXECUTE_OK {
        Ok(())
    } else {
        Err(format!("could not open {target} (ShellExecute error {})", code.0 as isize))
    }
}

pub(super) fn parse<T: Interface>(name: &str) -> Option<T> {
    com_init();
    unsafe { SHCreateItemFromParsingName(&HSTRING::from(name), None).ok() }
}

pub(super) fn display_name(item: &IShellItem, kind: SIGDN) -> Option<String> {
    unsafe {
        let raw = item.GetDisplayName(kind).ok()?;
        let name = raw.to_string().ok();
        CoTaskMemFree(Some(raw.0 as *const _));
        name.filter(|n| !n.is_empty())
    }
}

pub(super) fn children(folder: &IShellItem) -> impl Iterator<Item = IShellItem> {
    let items: Option<IEnumShellItems> = unsafe { folder.BindToHandler(None, &BHID_EnumItems).ok() };
    std::iter::from_fn(move || {
        let mut next = [None];
        unsafe { items.as_ref()?.Next(&mut next, None).ok()? };
        next[0].take()
    })
}
