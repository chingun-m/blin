use crate::{FileEntry, theme::Theme};
use ratatui::style::Color;

pub fn icon_for(entry: &FileEntry, theme: &Theme) -> (&'static str, Color) {
    if entry.is_broken {
        return ("\u{f071}", theme.broken_icon);
    }

    if entry.is_dir {
        return ("\u{f07b}", theme.folder_icon);
    }

    let ext = entry.name.rsplit('.').next().unwrap_or("");

    let (glyph, color) = match ext.to_ascii_lowercase().as_str() {
        "py" => ("\u{e73c}", theme.python_icon),
        "rs" => ("\u{e7a8}", theme.rust_icon),
        "java" => ("\u{e738}", theme.java_icon),
        "c" | "h" => ("\u{e61e}", theme.c_icon),
        "cpp" | "hpp" => ("\u{e61d}", theme.cpp_icon),
        "js" | "jsx" => ("\u{e74e}", theme.javascript_icon),
        "ts" | "tsx" => ("\u{e628}", theme.typescript_icon),
        "html" => ("\u{e736}", theme.html_icon),
        "css" => ("\u{e749}", theme.css_icon),
        "json" => ("\u{e60b}", theme.json_icon),
        "md" => ("\u{e73e}", theme.markdown_icon),
        "zip" => ("\u{f1c6}", theme.archive_icon),
        "png" | "jpg" | "jpeg" | "gif" | "webp" => ("\u{f1c5}", theme.image_icon),
        "txt" => ("\u{f0f6}", theme.text_icon),
        _ => ("\u{f15b}", theme.default_file_icon),
    };

    (glyph, color)
}
