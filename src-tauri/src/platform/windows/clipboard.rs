use clipboard_win::formats::{Html, RawData};

pub(super) fn copy_files(paths: &[String]) -> Result<(), String> {
    arboard::Clipboard::new().and_then(|mut cb| cb.set().file_list(paths)).map_err(|e| e.to_string())
}

pub(super) fn files() -> Vec<String> {
    arboard::Clipboard::new()
        .and_then(|mut cb| cb.get().file_list())
        .map(|paths| paths.into_iter().map(|p| p.to_string_lossy().into_owned()).collect())
        .unwrap_or_default()
}

pub(super) fn source_url() -> Option<String> {
    let format = Html::new()?.code();
    if !clipboard_win::is_format_avail(format) {
        return None;
    }
    let raw: Vec<u8> = clipboard_win::get_clipboard(RawData(format)).ok()?;
    let cf_html = String::from_utf8_lossy(&raw);
    image_src(&cf_html).or_else(|| page_url(&cf_html)).map(str::to_string)
}

pub(super) fn change_count() -> Option<u64> {
    clipboard_win::seq_num().map(|n| n.get() as u64)
}

fn image_src(cf_html: &str) -> Option<&str> {
    let tag = &cf_html[cf_html.find("<img")?..];
    let tag = &tag[..tag.find('>').unwrap_or(tag.len())];
    let value = &tag[tag.find(" src=")? + " src=".len()..];
    let quote = value.chars().next().filter(|c| matches!(c, '"' | '\''))?;
    let value = &value[1..];
    Some(&value[..value.find(quote)?]).filter(|v| !v.is_empty())
}

fn page_url(cf_html: &str) -> Option<&str> {
    cf_html
        .lines()
        .take_while(|l| !l.trim_start().starts_with('<'))
        .find_map(|l| l.strip_prefix("SourceURL:"))
        .map(str::trim)
        .filter(|u| !u.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    const COPIED_IMAGE: &str = "Version:0.9\r\nStartHTML:0000000180\r\nEndHTML:0000000330\r\n\
        StartFragment:0000000216\r\nEndFragment:0000000294\r\n\
        SourceURL:https://example.com/gallery\r\n<html><body><!--StartFragment-->\
        <img alt=\"a cat\" src=\"https://cdn.example.com/cat%20photo.png?w=800\"><!--EndFragment--></body></html>";

    #[test]
    fn a_copied_image_names_its_own_file() {
        assert_eq!(image_src(COPIED_IMAGE), Some("https://cdn.example.com/cat%20photo.png?w=800"));
    }

    #[test]
    fn copied_text_falls_back_to_the_page() {
        let text = "Version:0.9\r\nSourceURL: https://example.com/post\r\n<html><body>hi</body></html>";
        assert_eq!(image_src(text), None);
        assert_eq!(page_url(text), Some("https://example.com/post"));
    }

    #[test]
    fn data_src_is_not_the_image_source() {
        assert_eq!(image_src("<img data-src=\"x.png\">"), None);
    }
}
