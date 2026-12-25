#![windows_subsystem = "windows"]
use std::{env, path::PathBuf};

use eframe::{
    egui::{self, Color32, FontId, Label, RichText, ScrollArea, TextEdit, TextFormat, Ui, text::LayoutJob},
    App, CreationContext, Frame, NativeOptions,
};

use mdlight::{document_stats, effective_dialect, extract_title, filename_title, heading_anchor, load_text, parse_table_block, save_text, MarkdownDialect, MarkdownTable, PaneLayout};
use once_cell::sync::Lazy;
use syntect::{
    easy::HighlightLines,
    highlighting::{Style, Theme, ThemeSet},
    parsing::SyntaxSet,
    util::LinesWithEndings,
};

static SYNTAX_SET: Lazy<SyntaxSet> = Lazy::new(SyntaxSet::load_defaults_newlines);
static THEME_SET: Lazy<ThemeSet> = Lazy::new(ThemeSet::load_defaults);

fn theme() -> &'static Theme {
    THEME_SET
        .themes
        .get("base16-ocean.dark")
        .or_else(|| THEME_SET.themes.values().next())
        .expect("syntect themes available")
}

#[derive(Clone)]
enum PreviewItem {
    Heading { level: usize, text: String, anchor: String },
    Paragraph(String),
    Quote(String),
    ListItem { checked: Option<bool>, text: String },
    Table(MarkdownTable),
    CodeBlock { lines: Vec<LayoutJob> },
    Blank,
}

fn main() -> eframe::Result<()> {
    match parse_args() {
        Mode::SmokeTest { path } => {
            match load_text(&path) {
                Ok(text) => {
                    let stats = document_stats(&text);
                    let title = extract_title(&text).unwrap_or_else(|| filename_title(&path));
                    println!("title: {title}");
                    println!("lines: {}", stats.lines);
                    println!("words: {}", stats.words);
                    println!("chars: {}", stats.chars);
                    Ok(())
                }
                Err(err) => {
                    eprintln!("Could not open {}: {err}", path.display());
                    Ok(())
                }
            }
        }
        Mode::Gui { open_path } => {
            let native_options = NativeOptions {
                viewport: egui::ViewportBuilder::default()
                    .with_inner_size([1200.0, 820.0])
                    .with_min_inner_size([800.0, 560.0])
                    .with_title("MdLight"),
                ..Default::default()
            };

            eframe::run_native(
                "MdLight",
                native_options,
                Box::new(move |cc| Ok(Box::new(MdLightApp::new(cc, open_path)))),
            )
        }
    }
}

#[derive(Debug)]
enum Mode {
    Gui { open_path: Option<PathBuf> },
    SmokeTest { path: PathBuf },
}

fn parse_args() -> Mode {
    let mut args = env::args_os().skip(1);
    let mut open_path = None;

    while let Some(arg) = args.next() {
        if arg == "--smoke-test" {
            let path = args
                .next()
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("README.md"));
            return Mode::SmokeTest { path };
        }

        if arg == "--open" {
            open_path = args.next().map(PathBuf::from);
            continue;
        }

        if open_path.is_none() {
            open_path = Some(PathBuf::from(arg));
        }
    }

    Mode::Gui { open_path }
}

struct MdLightApp {
    path_input: String,
    current_path: Option<PathBuf>,
    text: String,
    dirty: bool,
    status: String,
    error: Option<String>,
    layout: PaneLayout,
    dialect: MarkdownDialect,
    preview_cache_text: String,
    preview_cache_dialect: MarkdownDialect,
    preview_cache_items: Vec<PreviewItem>,
    window_title_cache: String,
}

impl MdLightApp {
    fn new(_cc: &CreationContext<'_>, open_path: Option<PathBuf>) -> Self {
        let mut app = Self {
            path_input: String::new(),
            current_path: None,
            text: String::new(),
            dirty: false,
            status: "Ready".to_string(),
            error: None,
            layout: PaneLayout::default(),
            dialect: MarkdownDialect::default(),
            preview_cache_text: String::new(),
            preview_cache_dialect: MarkdownDialect::default(),
            preview_cache_items: Vec::new(),
            window_title_cache: String::new(),
        };

        if let Some(path) = open_path {
            app.load_path(path);
        }

        app
    }

    fn load_path(&mut self, path: PathBuf) {
        match load_text(&path) {
            Ok(text) => {
                self.text = text;
                self.current_path = Some(path.clone());
                self.path_input = path.to_string_lossy().to_string();
                self.dirty = false;
                self.status = format!("Loaded {}", path.display());
                self.error = None;
            }
            Err(err) => {
                self.error = Some(format!("Could not open {}: {err}", path.display()));
                self.status = "Open failed".to_string();
            }
        }
    }

    fn save_current(&mut self) {
        let path = self.current_path.clone().or_else(|| {
            let typed = self.path_input.trim();
            (!typed.is_empty()).then(|| PathBuf::from(typed))
        });

        let Some(path) = path else {
            self.error = Some("Choose a file path before saving".to_string());
            return;
        };

        match save_text(&path, &self.text) {
            Ok(()) => {
                self.current_path = Some(path.clone());
                self.path_input = path.to_string_lossy().to_string();
                self.dirty = false;
                self.status = format!("Saved {}", path.display());
                self.error = None;
            }
            Err(err) => {
                self.error = Some(format!("Could not save {}: {err}", path.display()));
                self.status = "Save failed".to_string();
            }
        }
    }

    fn save_as(&mut self) {
        let suggested = self.current_path.clone().or_else(|| {
            let typed = self.path_input.trim();
            (!typed.is_empty()).then(|| PathBuf::from(typed))
        });

        let mut dialog = rfd::FileDialog::new();
        if let Some(path) = suggested.as_ref() {
            if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
                dialog = dialog.set_file_name(name);
            }
            if let Some(dir) = path.parent() {
                dialog = dialog.set_directory(dir);
            }
        }

        if let Some(path) = dialog.save_file() {
            self.current_path = Some(path.clone());
            self.path_input = path.to_string_lossy().to_string();
            self.save_current();
        }
    }

    fn open_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new().pick_file() {
            self.load_path(path);
        }
    }

    fn new_document(&mut self) {
        self.current_path = None;
        self.path_input.clear();
        self.text.clear();
        self.dirty = false;
        self.status = "New document".to_string();
        self.error = None;
    }

    fn window_title(&self) -> String {
        let base = self
            .current_path
            .as_ref()
            .map(|path| filename_title(path))
            .unwrap_or_else(|| "Untitled".to_string());
        if self.dirty {
            format!("{base} • MdLight")
        } else {
            format!("{base} — MdLight")
        }
    }
}

impl App for MdLightApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut Frame) {
        let current_title = self.window_title();
        if current_title != self.window_title_cache {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(current_title.clone()));
            self.window_title_cache = current_title;
        }

        if ctx.input(|i| i.key_pressed(egui::Key::S) && i.modifiers.command) {
            self.save_current();
        }
        if ctx.input(|i| i.key_pressed(egui::Key::O) && i.modifiers.command) {
            self.open_dialog();
        }

        let preview_dialect = effective_dialect(self.dialect, &self.text);
        if self.preview_cache_text != self.text || self.preview_cache_dialect != preview_dialect {
            self.preview_cache_items = build_preview_items(&self.text, preview_dialect);
            self.preview_cache_text = self.text.clone();
            self.preview_cache_dialect = preview_dialect;
        }

        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label("Path");
                let response = ui.add(
                    TextEdit::singleline(&mut self.path_input)
                        .hint_text(r"C:\Users\charv\Notes\draft.md")
                        .desired_width(420.0),
                );
                if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    let typed = self.path_input.trim();
                    if !typed.is_empty() {
                        self.load_path(PathBuf::from(typed));
                    }
                }

                if ui.button("Open").clicked() {
                    let typed = self.path_input.trim();
                    if typed.is_empty() {
                        self.open_dialog();
                    } else {
                        self.load_path(PathBuf::from(typed));
                    }
                }
                if ui.button("Browse").clicked() {
                    self.open_dialog();
                }
                if ui.button("Save").clicked() {
                    self.save_current();
                }
                if ui.button("Save As").clicked() {
                    self.save_as();
                }
                if ui.button("New").clicked() {
                    self.new_document();
                }
                ui.separator();
                ui.toggle_value(&mut self.layout.editor_visible, "Editor");
                ui.toggle_value(&mut self.layout.preview_visible, "Preview");
                ui.separator();
                ui.label("Dialect");
                egui::ComboBox::from_id_salt("dialect_picker")
                    .selected_text(self.dialect.label())
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.dialect, MarkdownDialect::Auto, "Auto");
                        ui.selectable_value(&mut self.dialect, MarkdownDialect::CommonMark, "CommonMark");
                        ui.selectable_value(&mut self.dialect, MarkdownDialect::Gfm, "GFM");
                    });
            });

            if let Some(err) = &self.error {
                ui.add_space(4.0);
                ui.label(RichText::new(err).color(Color32::from_rgb(220, 100, 100)));
            }
        });

        match (self.layout.editor_visible, self.layout.preview_visible) {
            (true, true) => {
                egui::SidePanel::left("editor")
                    .resizable(true)
                    .default_width(520.0)
                    .show(ctx, |ui| {
                        render_editor(ui, &mut self.text, &mut self.dirty, &mut self.status);
                    });

                egui::CentralPanel::default().show(ctx, |ui| {
                    render_preview(ui, &self.text, &self.preview_cache_items, effective_dialect(self.dialect, &self.text));
                });
            }
            (true, false) => {
                egui::CentralPanel::default().show(ctx, |ui| {
                    render_editor(ui, &mut self.text, &mut self.dirty, &mut self.status);
                });
            }
            (false, true) => {
                egui::CentralPanel::default().show(ctx, |ui| {
                    render_preview(ui, &self.text, &self.preview_cache_items, effective_dialect(self.dialect, &self.text));
                });
            }
            (false, false) => {
                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.centered_and_justified(|ui| {
                        ui.label("Both editor and preview are hidden");
                    });
                });
            }
        }

        egui::TopBottomPanel::bottom("status")
            .resizable(false)
            .show(ctx, |ui| {
                let stats = document_stats(&self.text);
                ui.horizontal_wrapped(|ui| {
                    ui.label(&self.status);
                    ui.separator();
                    ui.label(format!("{} lines", stats.lines));
                    ui.label(format!("{} words", stats.words));
                    ui.label(format!("{} chars", stats.chars));
                    if let Some(path) = &self.current_path {
                        ui.separator();
                        ui.label(path.display().to_string());
                    }
                    ui.separator();
                    ui.label(format!("{}", preview_dialect.label()));
                    if self.dirty {
                        ui.separator();
                        ui.label(RichText::new("modified").italics());
                    }
                });
            });
    }
}

fn render_editor(ui: &mut Ui, text: &mut String, dirty: &mut bool, status: &mut String) {
    ui.heading("Editor");
    ui.add_space(6.0);
    let response = ui.add_sized(
        ui.available_size(),
        TextEdit::multiline(text)
            .desired_rows(40)
            .lock_focus(true)
            .code_editor(),
    );
    if response.changed() {
        *dirty = true;
        *status = "Edited".to_string();
    }
}

fn render_preview(ui: &mut Ui, text: &str, items: &[PreviewItem], dialect: MarkdownDialect) {
    let title = extract_title(text).unwrap_or_else(|| "Preview".to_string());

    ui.horizontal_wrapped(|ui| {
        ui.heading(title);
        ui.separator();
        ui.label(format!("{} mode", dialect.label()));
    });
    ui.separator();

    ScrollArea::vertical().show(ui, |ui| {
        render_preview_items(ui, items);
    });
}

#[allow(dead_code)]
fn render_markdown(ui: &mut Ui, text: &str, dialect: MarkdownDialect) {
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    let mut i = 0usize;
    let mut in_code = false;
    let mut code_lines = Vec::new();
    let mut code_lang = String::new();
    let mut table_index = 0usize;
    let mut anchors = std::collections::HashMap::<String, egui::Rect>::new();
    let mut requested_anchor: Option<String> = None;

    let flush_code = |ui: &mut Ui, code_lines: &mut Vec<String>, code_lang: &str| {
        if code_lines.is_empty() {
            return;
        }
        ui.group(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            let code = code_lines.join("
");
            render_code_block(ui, &code, code_lang);
        });
        code_lines.clear();
    };

    while i < lines.len() {
        let trimmed = lines[i].trim_end();

        if trimmed.starts_with("```") {
            if in_code {
                flush_code(ui, &mut code_lines, &code_lang);
                code_lang.clear();
            } else {
                code_lang = trimmed.trim_start_matches("```").trim().to_string();
            }
            in_code = !in_code;
            i += 1;
            continue;
        }

        if in_code {
            code_lines.push(lines[i].clone());
            i += 1;
            continue;
        }

        if trimmed.is_empty() {
            ui.add_space(6.0);
            i += 1;
            continue;
        }

        if dialect == MarkdownDialect::Gfm {
            if let Some(table) = parse_table_block(&lines, i) {
                render_table(ui, &table, table_index);
                table_index += 1;
                i += table.consumed;
                continue;
            }
            if let Some((checked, content)) = task_list_item(trimmed) {
                ui.horizontal_wrapped(|ui| {
                    ui.label(if checked { "☑" } else { "☐" });
                    render_inline_text(ui, content, &mut requested_anchor);
                });
                i += 1;
                continue;
            }
        }

        if let Some((level, content)) = heading(trimmed) {
            let response = match level {
                1 => ui.heading(content),
                2 => ui.label(RichText::new(content).size(24.0).strong()),
                3 => ui.label(RichText::new(content).size(20.0).strong()),
                4 => ui.label(RichText::new(content).size(18.0).strong()),
                5 => ui.label(RichText::new(content).size(16.0).strong()),
                _ => ui.label(RichText::new(content).size(14.0).strong()),
            };
            anchors.insert(heading_anchor(content), response.rect);
            i += 1;
            continue;
        }

        if let Some(content) = trimmed.strip_prefix("> ") {
            ui.label(RichText::new(content).italics().color(Color32::from_gray(140)));
            i += 1;
            continue;
        }

        if let Some(content) = list_item(trimmed) {
            ui.horizontal_wrapped(|ui| {
                ui.label("•");
                render_inline_text(ui, content, &mut requested_anchor);
            });
            i += 1;
            continue;
        }

        render_inline_text(ui, trimmed, &mut requested_anchor);
        i += 1;
    }

    if in_code {
        flush_code(ui, &mut code_lines, &code_lang);
    }

    if let Some(anchor) = requested_anchor {
        if let Some(rect) = anchors.get(&anchor) {
            ui.scroll_to_rect(*rect, Some(egui::Align::Center));
        }
    }
}

fn render_inline_text(ui: &mut Ui, text: &str, requested_anchor: &mut Option<String>) {
    let mut rest = text;
    ui.horizontal_wrapped(|ui| {
        while let Some(start) = rest.find('[') {
            let (before, after) = rest.split_at(start);
            if !before.is_empty() {
                ui.label(before);
            }
            if let Some((label, dest, consumed)) = parse_markdown_link(after) {
                if dest.starts_with('#') {
                    if ui.link(label).clicked() {
                        *requested_anchor = Some(dest.trim_start_matches('#').to_string());
                    }
                } else {
                    ui.hyperlink_to(label, dest);
                }
                rest = &after[consumed..];
                continue;
            }
            ui.label(after);
            rest = "";
            return;
        }
        if !rest.is_empty() {
            ui.label(rest);
        }
    });
}

fn parse_markdown_link(text: &str) -> Option<(&str, String, usize)> {
    if !text.starts_with('[') {
        return None;
    }
    let close = text.find(']')?;
    let after = text.get(close + 1..)?;
    if !after.starts_with('(') {
        return None;
    }
    let end = after.find(')')?;
    let label = &text[1..close];
    let dest = after[1..end].trim().to_string();
    Some((label, dest, close + 1 + end + 1))
}

fn render_code_block(ui: &mut Ui, code: &str, lang: &str) {
    let syntax = SYNTAX_SET
        .find_syntax_by_token(lang)
        .or_else(|| SYNTAX_SET.find_syntax_by_extension(lang))
        .unwrap_or_else(|| SYNTAX_SET.find_syntax_plain_text());
    let mut highlighter = HighlightLines::new(syntax, theme());

    for line in LinesWithEndings::from(code) {
        let ranges = highlighter
            .highlight_line(line, &SYNTAX_SET)
            .unwrap_or_else(|_| vec![(Style::default(), line)]);

        let mut job = LayoutJob::default();
        job.wrap.max_width = f32::INFINITY;
        for (style, text) in ranges {
            job.append(
                text,
                0.0,
                TextFormat {
                    font_id: FontId::monospace(13.0),
                    color: syntect_style_to_color(style),
                    ..Default::default()
                },
            );
        }
        ui.add(Label::new(job));
    }
}

fn syntect_style_to_color(style: Style) -> Color32 {
    Color32::from_rgb(style.foreground.r, style.foreground.g, style.foreground.b)
}

fn render_table(ui: &mut Ui, table: &MarkdownTable, table_index: usize) {
    ui.group(|ui| {
        ui.add_space(2.0);
        egui::Grid::new(format!("mdlight_table_{table_index}"))
            .striped(true)
            .spacing([16.0, 4.0])
            .show(ui, |ui| {
                for header in &table.headers {
                    ui.label(RichText::new(header).strong());
                }
                ui.end_row();

                for row in &table.rows {
                    for cell in row {
                        ui.label(cell);
                    }
                    for _ in row.len()..table.headers.len() {
                        ui.label("");
                    }
                    ui.end_row();
                }
            });
        ui.add_space(2.0);
    });
}

fn task_list_item(line: &str) -> Option<(bool, &str)> {
    for prefix in ["- [ ] ", "* [ ] ", "+ [ ] "] {
        if let Some(rest) = line.strip_prefix(prefix) {
            return Some((false, rest.trim()));
        }
    }
    for prefix in ["- [x] ", "- [X] ", "* [x] ", "* [X] ", "+ [x] ", "+ [X] "] {
        if let Some(rest) = line.strip_prefix(prefix) {
            return Some((true, rest.trim()));
        }
    }
    None
}

fn build_preview_items(text: &str, dialect: MarkdownDialect) -> Vec<PreviewItem> {
    let lines: Vec<String> = text.lines().map(|line| line.to_string()).collect();
    let mut items = Vec::new();
    let mut i = 0usize;
    let mut in_code = false;
    let mut code_lines = Vec::new();
    let mut code_lang = String::new();

    while i < lines.len() {
        let trimmed = lines[i].trim_end();

        if trimmed.starts_with("```") {
            if in_code {
                let code = code_lines.join("
");
                items.push(PreviewItem::CodeBlock {
                    lines: highlight_code_block(&code_lang, &code),
                });
                code_lines.clear();
                code_lang.clear();
            } else {
                code_lang = trimmed.trim_start_matches("```").trim().to_string();
            }
            in_code = !in_code;
            i += 1;
            continue;
        }

        if in_code {
            code_lines.push(lines[i].clone());
            i += 1;
            continue;
        }

        if trimmed.is_empty() {
            items.push(PreviewItem::Blank);
            i += 1;
            continue;
        }

        if dialect == MarkdownDialect::Gfm {
            if let Some(table) = parse_table_block(&lines, i) {
                let consumed = table.consumed;
                items.push(PreviewItem::Table(table));
                i += consumed;
                continue;
            }
            if let Some((checked, content)) = task_list_item(trimmed) {
                items.push(PreviewItem::ListItem {
                    checked: Some(checked),
                    text: content.to_string(),
                });
                i += 1;
                continue;
            }
        }

        if let Some((level, content)) = heading(trimmed) {
            items.push(PreviewItem::Heading {
                level,
                text: content.to_string(),
                anchor: heading_anchor(content),
            });
            i += 1;
            continue;
        }

        if let Some(content) = trimmed.strip_prefix("> ") {
            items.push(PreviewItem::Quote(content.to_string()));
            i += 1;
            continue;
        }

        if let Some(content) = list_item(trimmed) {
            items.push(PreviewItem::ListItem {
                checked: None,
                text: content.to_string(),
            });
            i += 1;
            continue;
        }

        items.push(PreviewItem::Paragraph(trimmed.to_string()));
        i += 1;
    }

    if in_code {
        let code = code_lines.join("
");
        items.push(PreviewItem::CodeBlock {
            lines: highlight_code_block(&code_lang, &code),
        });
    }

    items
}

fn render_preview_items(ui: &mut Ui, items: &[PreviewItem]) {
    let mut anchors = std::collections::HashMap::<String, egui::Rect>::new();
    let mut requested_anchor: Option<String> = None;
    let mut table_index = 0usize;

    for item in items {
        match item {
            PreviewItem::Blank => ui.add_space(6.0),
            PreviewItem::Heading { level, text, anchor } => {
                let response = match level {
                    1 => ui.heading(text),
                    2 => ui.label(RichText::new(text).size(24.0).strong()),
                    3 => ui.label(RichText::new(text).size(20.0).strong()),
                    4 => ui.label(RichText::new(text).size(18.0).strong()),
                    5 => ui.label(RichText::new(text).size(16.0).strong()),
                    _ => ui.label(RichText::new(text).size(14.0).strong()),
                };
                anchors.insert(anchor.clone(), response.rect);
            }
            PreviewItem::Quote(text) => {
                ui.label(RichText::new(text).italics().color(Color32::from_gray(140)));
            }
            PreviewItem::ListItem { checked, text } => {
                ui.horizontal_wrapped(|ui| {
                    match checked {
                        Some(true) => {
                            ui.label("☑");
                        }
                        Some(false) => {
                            ui.label("☐");
                        }
                        None => {
                            ui.label("•");
                        }
                    }
                    render_inline_text(ui, text, &mut requested_anchor);
                });
            }
            PreviewItem::Paragraph(text) => {
                render_inline_text(ui, text, &mut requested_anchor);
            }
            PreviewItem::Table(table) => {
                render_table(ui, table, table_index);
                table_index += 1;
            }
            PreviewItem::CodeBlock { lines } => {
                render_highlighted_code_block(ui, lines);
            }
        }
    }

    if let Some(anchor) = requested_anchor {
        if let Some(rect) = anchors.get(&anchor) {
            ui.scroll_to_rect(*rect, Some(egui::Align::Center));
        }
    }
}

fn highlight_code_block(lang: &str, code: &str) -> Vec<LayoutJob> {
    let syntax = SYNTAX_SET
        .find_syntax_by_token(lang)
        .or_else(|| SYNTAX_SET.find_syntax_by_extension(lang))
        .unwrap_or_else(|| SYNTAX_SET.find_syntax_plain_text());
    let mut highlighter = HighlightLines::new(syntax, theme());
    let mut out = Vec::new();

    for line in LinesWithEndings::from(code) {
        let ranges = highlighter
            .highlight_line(line, &SYNTAX_SET)
            .unwrap_or_else(|_| vec![(Style::default(), line)]);

        let mut job = LayoutJob::default();
        job.wrap.max_width = f32::INFINITY;
        for (style, text) in ranges {
            job.append(
                text,
                0.0,
                TextFormat {
                    font_id: FontId::monospace(13.0),
                    color: syntect_style_to_color(style),
                    ..Default::default()
                },
            );
        }
        out.push(job);
    }

    out
}

fn render_highlighted_code_block(ui: &mut Ui, lines: &[LayoutJob]) {
    ui.group(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        for job in lines {
            ui.add(Label::new(job.clone()));
        }
    });
}

fn heading(line: &str) -> Option<(usize, &str)> {
    let level = line.chars().take_while(|ch| *ch == '#').count();
    if !(1..=6).contains(&level) {
        return None;
    }
    let after = &line[level..];
    let content = after.strip_prefix(' ')?;
    Some((level, content.trim_end_matches('#').trim()))
}

fn list_item(line: &str) -> Option<&str> {
    for prefix in ["- ", "* ", "+ "] {
        if let Some(rest) = line.strip_prefix(prefix) {
            return Some(rest.trim());
        }
    }
    None
}
