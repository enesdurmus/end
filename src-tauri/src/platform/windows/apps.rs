use super::shell::{children, com_init, display_name};
use super::AppEntry;
use windows::Win32::UI::Shell::{
    IShellItem, SHGetKnownFolderItem, FOLDERID_AppsFolder, KF_FLAG_DEFAULT, SIGDN_NORMALDISPLAY,
    SIGDN_PARENTRELATIVEPARSING,
};

const APPS_FOLDER: &str = "shell:AppsFolder\\";

pub(super) fn list_apps() -> Vec<AppEntry> {
    com_init();
    let Ok(folder) = (unsafe { SHGetKnownFolderItem::<IShellItem>(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None) })
    else {
        return Vec::new();
    };
    let mut out: Vec<AppEntry> = children(&folder)
        .filter_map(|item| {
            let name = display_name(&item, SIGDN_NORMALDISPLAY)?;
            let id = display_name(&item, SIGDN_PARENTRELATIVEPARSING)?;
            Some(AppEntry { name, path: format!("{APPS_FOLDER}{id}") })
        })
        .collect();
    out.sort_by_key(|a| a.name.to_lowercase());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_start_menu_lists_launchable_apps() {
        let apps = list_apps();
        assert!(!apps.is_empty());
        assert!(apps.iter().all(|a| a.path.starts_with(APPS_FOLDER) && !a.name.is_empty()));
    }
}
