use super::{AppEntry, Platform};

mod apps;
mod clipboard;
mod icons;
mod input;
mod process;
mod search;
mod shell;
mod snap;
mod window;

pub(crate) use window::suppress_system_menu;

pub struct Windows;

impl Platform for Windows {
    fn list_apps(&self) -> Vec<AppEntry> {
        apps::list_apps()
    }

    fn app_icon(&self, app_path: &str) -> Option<String> {
        icons::app_icon(app_path)
    }

    fn open_path(&self, path: &str) -> Result<(), String> {
        shell::open(path)
    }

    fn search_files(&self, query: &str) -> Vec<AppEntry> {
        search::search_files(query)
    }

    fn frontmost_app_other_than(&self, _own: &str) -> Option<String> {
        input::foreground_window_of_another_process()
    }

    fn restore_focus(&self, prev: Option<String>) {
        input::restore_focus(prev);
    }

    fn paste(&self, prev: Option<String>) {
        input::paste(prev);
    }

    fn copy_files(&self, paths: &[String]) -> Result<(), String> {
        clipboard::copy_files(paths)
    }

    fn clipboard_files(&self) -> Vec<String> {
        clipboard::files()
    }

    fn clipboard_source_url(&self) -> Option<String> {
        clipboard::source_url()
    }

    fn app_name(&self, window_id: &str) -> Option<String> {
        process::app_name(input::window_from_id(window_id)?)
    }

    fn clipboard_change_count(&self) -> Option<u64> {
        clipboard::change_count()
    }

    fn accessibility_granted(&self) -> bool {
        true
    }

    fn open_accessibility_settings(&self) -> Result<(), String> {
        Ok(())
    }

    fn screenshot_region(&self) -> Result<(), String> {
        shell::open("ms-screenclip:")
    }

    fn place_window(&self, action: crate::snap::Action) -> Result<(), String> {
        snap::place(action)
    }

    fn setup_window_management(&self) -> Option<String> {
        None
    }
}
