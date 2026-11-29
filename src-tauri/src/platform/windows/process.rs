use std::path::Path;
use windows::core::{HSTRING, PWSTR};
use windows::Win32::Foundation::{CloseHandle, HWND};
use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId;

pub(super) fn process_id(hwnd: HWND) -> Option<u32> {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    (pid != 0).then_some(pid)
}

pub(super) fn app_name(hwnd: HWND) -> Option<String> {
    let exe = exe_path(process_id(hwnd)?)?;
    file_description(&exe).or_else(|| file_stem(&exe))
}

pub(super) fn exe_stem(hwnd: HWND) -> Option<String> {
    file_stem(&exe_path(process_id(hwnd)?)?)
}

fn file_stem(path: &str) -> Option<String> {
    Some(Path::new(path).file_stem()?.to_string_lossy().into_owned())
}

fn exe_path(pid: u32) -> Option<String> {
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let queried = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len);
        let _ = CloseHandle(process);
        queried.ok()?;
        Some(String::from_utf16_lossy(&buf[..len as usize]))
    }
}

fn file_description(exe: &str) -> Option<String> {
    let path = HSTRING::from(exe);
    unsafe {
        let size = GetFileVersionInfoSizeW(&path, None);
        if size == 0 {
            return None;
        }
        let mut block = vec![0u8; size as usize];
        GetFileVersionInfoW(&path, None, size, block.as_mut_ptr().cast()).ok()?;
        let (translation, bytes) = query(&block, "\\VarFileInfo\\Translation")?;
        if bytes < 4 {
            return None;
        }
        let pair = read_u16s(translation, 2);
        let (lang, codepage) = (pair[0], pair[1]);
        let key = format!("\\StringFileInfo\\{lang:04x}{codepage:04x}\\FileDescription");
        let (text, chars) = query(&block, &key)?;
        let text = String::from_utf16_lossy(&read_u16s(text, chars as usize));
        let text = text.trim_end_matches('\0').trim();
        (!text.is_empty()).then(|| text.to_string())
    }
}

unsafe fn query(block: &[u8], key: &str) -> Option<(*const u16, u32)> {
    let mut ptr = std::ptr::null_mut();
    let mut len = 0u32;
    let found = VerQueryValueW(block.as_ptr().cast(), &HSTRING::from(key), &mut ptr, &mut len).as_bool();
    (found && !ptr.is_null() && len > 0).then_some((ptr as *const u16, len))
}

unsafe fn read_u16s(ptr: *const u16, count: usize) -> Vec<u16> {
    (0..count).map(|i| ptr.add(i).read_unaligned()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_binaries_describe_themselves() {
        let notepad = format!("{}\\System32\\notepad.exe", std::env::var("SystemRoot").unwrap_or_default());
        assert!(file_description(&notepad).is_some_and(|d| !d.is_empty()));
    }
}
