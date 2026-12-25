use std::{
    fs,
    io,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DocumentStats {
    pub lines: usize,
    pub words: usize,
    pub chars: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PaneLayout {
    pub editor_visible: bool,
    pub preview_visible: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkdownDialect {
    Auto,
    CommonMark,
    Gfm,
}

impl Default for MarkdownDialect {
    fn default() -> Self {
        Self::Auto
    }
}

impl MarkdownDialect {
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::CommonMark => "CommonMark",
            Self::Gfm => "GFM",
        }
    }
}

pub fn effective_dialect(selection: MarkdownDialect, text: &str) -> MarkdownDialect {
    match selection {
        MarkdownDialect::Auto => {
            if looks_like_gfm(text) {
                MarkdownDialect::Gfm
            } else {
                MarkdownDialect::CommonMark
            }
        }
        other => other,
    }
}

pub fn looks_like_gfm(text: &str) -> bool {
    let lines: Vec<&str> = text.lines().collect();

    if lines.iter().any(|line| {
        let trimmed = line.trim_start();
        matches!(trimmed, _ if trimmed.starts_with("- [ ]") || trimmed.starts_with("- [x]") || trimmed.starts_with("- [X]"))
            || trimmed.contains("~~")
    }) {
        return true;
    }

    lines.windows(2).any(|pair| {
        let first = pair[0].trim();
        let second = pair[1].trim();
        first.contains('|') && second.len() >= 3 && second.chars().all(|ch| ch == '|' || ch == '-' || ch == ':' || ch.is_whitespace())
    })
}

impl Default for PaneLayout {
    fn default() -> Self {
        Self {
            editor_visible: true,
            preview_visible: true,
        }
    }
}

impl PaneLayout {
    pub fn toggle_editor(&mut self) {
        self.editor_visible = !self.editor_visible;
    }

    pub fn toggle_preview(&mut self) {
        self.preview_visible = !self.preview_visible;
    }
}

pub fn document_stats(text: &str) -> DocumentStats {
    DocumentStats {
        lines: text.lines().count(),
        words: text.split_whitespace().count(),
        chars: text.chars().count(),
    }
}

pub fn extract_title(markdown: &str) -> Option<String> {
    for line in markdown.lines() {
        let trimmed = line.trim_start();
        if !trimmed.starts_with('#') {
            continue;
        }

        let hashes = trimmed.chars().take_while(|ch| *ch == '#').count();
        if !(1..=6).contains(&hashes) {
            continue;
        }

        let rest = trimmed[hashes..].trim_start();
        if rest.is_empty() {
            continue;
        }

        return Some(rest.trim_end_matches('#').trim().to_string());
    }

    None
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkdownTable {
    pub consumed: usize,
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

pub fn parse_table_block(lines: &[String], start: usize) -> Option<MarkdownTable> {
    let header_line = lines.get(start)?.trim();
    let separator_line = lines.get(start + 1)?.trim();
    if !header_line.contains("|") || !is_table_separator(separator_line) {
        return None;
    }

    let headers = split_table_row(header_line);
    if headers.is_empty() {
        return None;
    }

    let mut rows = Vec::new();
    let mut consumed = 2;
    for line in lines.iter().skip(start + 2) {
        let trimmed = line.trim();
        if trimmed.is_empty() || !trimmed.contains("|") || is_table_separator(trimmed) {
            break;
        }
        rows.push(split_table_row(trimmed));
        consumed += 1;
    }

    Some(MarkdownTable { consumed, headers, rows })
}

fn split_table_row(line: &str) -> Vec<String> {
    let trimmed = line.trim().trim_matches('|');
    trimmed.split('|').map(|cell| cell.trim().to_string()).collect()
}

fn is_table_separator(line: &str) -> bool {
    let trimmed = line.trim().trim_matches('|');
    !trimmed.is_empty()
        && trimmed.split('|').all(|cell| {
            cell.trim().chars().all(|ch| ch == '-' || ch == ':' || ch.is_whitespace())
        })
}

pub fn heading_anchor(text: &str) -> String {
    let mut out = String::new();
    let mut prev_hyphen = false;

    for ch in text.chars().flat_map(|c| c.to_lowercase()) {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            prev_hyphen = false;
        } else if ch.is_whitespace() || ch == '-' || ch == '_' {
            if !out.is_empty() && !prev_hyphen {
                out.push('-');
                prev_hyphen = true;
            }
        }
    }

    while out.ends_with('-') {
        out.pop();
    }
    while out.starts_with('-') {
        out.remove(0);
    }
    out
}

pub fn load_text(path: impl AsRef<Path>) -> io::Result<String> {
    fs::read_to_string(path)
}

pub fn save_text(path: impl AsRef<Path>, text: &str) -> io::Result<()> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, text)
}

pub fn filename_title(path: &Path) -> String {
    path.file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.trim().is_empty())
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| "Untitled".to_string())
}

pub fn normalize_path(path: impl AsRef<Path>) -> PathBuf {
    path.as_ref().to_path_buf()
}

#[cfg(test)]
mod tests {
    use super::{document_stats, effective_dialect, extract_title, heading_anchor, looks_like_gfm, parse_table_block, MarkdownDialect, PaneLayout};

    #[test]
    fn extracts_the_first_heading_as_title() {
        let markdown = "\n\n# Project Notes\n\nBody text.\n";

        assert_eq!(extract_title(markdown), Some("Project Notes".to_string()));
    }

    #[test]
    fn falls_back_when_no_heading_exists() {
        assert_eq!(extract_title("just text"), None);
    }


    #[test]
    fn layout_defaults_to_both_visible() {
        let layout = PaneLayout::default();

        assert!(layout.editor_visible);
        assert!(layout.preview_visible);
    }

    #[test]
    fn toggles_editor_visibility() {
        let mut layout = PaneLayout::default();

        layout.toggle_editor();
        assert!(!layout.editor_visible);

        layout.toggle_editor();
        assert!(layout.editor_visible);
    }

    #[test]
    fn toggles_preview_visibility() {
        let mut layout = PaneLayout::default();

        layout.toggle_preview();
        assert!(!layout.preview_visible);

        layout.toggle_preview();
        assert!(layout.preview_visible);
    }

    #[test]
    fn detects_gfm_features_in_task_lists_and_tables() {
        assert!(looks_like_gfm("- [ ] task
- [x] done
"));
        assert!(looks_like_gfm("name | value
--- | ---
"));
    }

    #[test]
    fn auto_uses_commonmark_for_plain_text() {
        assert_eq!(effective_dialect(MarkdownDialect::Auto, "plain text"), MarkdownDialect::CommonMark);
    }

    #[test]
    fn auto_uses_gfm_when_gfm_features_are_present() {
        assert_eq!(effective_dialect(MarkdownDialect::Auto, "- [ ] task"), MarkdownDialect::Gfm);
    }


    #[test]
    fn parses_a_simple_table_block() {
        let lines = vec![
            "| Name | Role |".to_string(),
            "|---|---|".to_string(),
            "| Alice | Editor |".to_string(),
            "| Bob | Reviewer |".to_string(),
        ];

        let table = parse_table_block(&lines, 0).expect("table should parse");
        assert_eq!(table.consumed, 4);
        assert_eq!(table.headers, vec!["Name".to_string(), "Role".to_string()]);
        assert_eq!(table.rows, vec![
            vec!["Alice".to_string(), "Editor".to_string()],
            vec!["Bob".to_string(), "Reviewer".to_string()],
        ]);
    }


    #[test]
    fn builds_github_style_heading_anchors() {
        assert_eq!(heading_anchor("1. Purpose"), "1-purpose");
        assert_eq!(heading_anchor("4.2 Nested quote"), "42-nested-quote");
        assert_eq!(heading_anchor("8.2.1 Additional filler"), "821-additional-filler");
    }

    #[test]
    fn counts_lines_words_and_chars() {
        let stats = document_stats("one two\nthree\n");

        assert_eq!(stats.lines, 2);
        assert_eq!(stats.words, 3);
        assert_eq!(stats.chars, 14);
    }
}
