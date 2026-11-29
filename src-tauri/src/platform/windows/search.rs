use super::shell::com_init;
use super::AppEntry;
use windows::core::{Result, HSTRING};
use windows::Storage::Search::{FolderDepth, IndexerOption, QueryOptions};
use windows::Storage::StorageFolder;

const MAX_RESULTS: u32 = 20;

pub(super) fn search_files(query: &str) -> Vec<AppEntry> {
    let query = query.trim();
    if query.is_empty() {
        return Vec::new();
    }
    com_init();
    indexed(&name_filter(query), &home()).unwrap_or_else(|e| {
        eprintln!("file search: {e}");
        Vec::new()
    })
}

fn indexed(filter: &str, location: &str) -> Result<Vec<AppEntry>> {
    let options = QueryOptions::new()?;
    options.SetFolderDepth(FolderDepth::Deep)?;
    options.SetIndexerOption(IndexerOption::OnlyUseIndexer)?;
    options.SetUserSearchFilter(&HSTRING::from(filter))?;
    let folder = StorageFolder::GetFolderFromPathAsync(&HSTRING::from(location))?.join()?;
    let items = folder.CreateItemQueryWithOptions(&options)?.GetItemsAsync(0, MAX_RESULTS)?.join()?;
    items.into_iter().map(|i| Ok(AppEntry { name: i.Name()?.to_string(), path: i.Path()?.to_string() })).collect()
}

fn home() -> String {
    std::env::var("USERPROFILE").unwrap_or_default()
}

fn name_filter(query: &str) -> String {
    format!("System.FileName:~=\"{}\"", query.replace('"', ""))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_query_only_matches_file_names() {
        assert_eq!(name_filter("my \"notes\""), "System.FileName:~=\"my notes\"");
    }

    #[test]
    fn a_blank_query_finds_nothing() {
        assert!(search_files("   ").is_empty());
    }
}

