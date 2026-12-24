use crate::{editor, fonts, shortcuts};
use eframe::egui::{
    self, pos2, vec2, Color32, CornerRadius, FontId, Margin, RichText, Sense, Stroke, StrokeKind,
};
use json_text_tool::{
    folding::{FoldMarker, FoldState},
    search,
    tabs::Tabs,
    Workspace,
};
use std::{collections::HashMap, ops::Range};

const TAB_HEIGHT: f32 = 30.0;
const TAB_RADIUS: u8 = 7;
const TAB_FONT_SIZE: f32 = 13.5;
const TAB_CLOSE_SIZE: f32 = 20.0;

struct TabPalette {
    bar: Color32,
    active_fill: Color32,
    active_border: Color32,
    hover_fill: Color32,
    active_text: Color32,
    inactive_text: Color32,
    icon: Color32,
    icon_hover_fill: Color32,
    accent: Color32,
    shadow: Color32,
}

impl TabPalette {
    fn from_visuals(visuals: &egui::Visuals) -> Self {
        if visuals.dark_mode {
            Self {
                bar: Color32::from_rgb(31, 33, 37),
                active_fill: Color32::from_rgb(45, 48, 54),
                active_border: Color32::from_rgb(63, 67, 75),
                hover_fill: Color32::from_rgb(43, 46, 51),
                active_text: Color32::from_rgb(242, 243, 245),
                inactive_text: Color32::from_rgb(154, 160, 169),
                icon: Color32::from_rgb(154, 160, 169),
                icon_hover_fill: Color32::from_rgb(66, 70, 78),
                accent: Color32::from_rgb(76, 154, 255),
                shadow: Color32::from_black_alpha(96),
            }
        } else {
            Self {
                bar: Color32::from_rgb(238, 240, 244),
                active_fill: Color32::WHITE,
                active_border: Color32::from_rgb(211, 216, 223),
                hover_fill: Color32::from_rgb(226, 230, 235),
                active_text: Color32::from_rgb(29, 31, 36),
                inactive_text: Color32::from_rgb(95, 101, 110),
                icon: Color32::from_rgb(124, 130, 139),
                icon_hover_fill: Color32::from_rgb(224, 227, 232),
                accent: Color32::from_rgb(10, 132, 255),
                shadow: Color32::from_black_alpha(20),
            }
        }
    }
}

struct TabAction {
    response: egui::Response,
    close_clicked: bool,
}

fn tab_widget(
    ui: &mut egui::Ui,
    id: u64,
    title: &str,
    active: bool,
    last_tab: bool,
    palette: &TabPalette,
) -> TabAction {
    let text_color = if active {
        palette.active_text
    } else {
        palette.inactive_text
    };
    let galley = ui.painter().layout_no_wrap(
        title.to_owned(),
        FontId::proportional(TAB_FONT_SIZE),
        text_color,
    );
    let width = 12.0 + galley.size().x + TAB_CLOSE_SIZE + 10.0;
    let (rect, response) = ui.allocate_exact_size(vec2(width, TAB_HEIGHT), Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let radius = CornerRadius::same(TAB_RADIUS);

    let close_rect = egui::Rect::from_center_size(
        pos2(rect.right() - 15.0, rect.center().y),
        vec2(TAB_CLOSE_SIZE, TAB_CLOSE_SIZE),
    );
    let close_response = ui
        .interact(close_rect, ui.id().with(("close-tab", id)), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    let close_hovered = close_response.hovered();
    let hovered = response.hovered() || close_hovered;

    if active {
        ui.painter().add(
            egui::epaint::Shadow {
                offset: [0, 1],
                blur: 3,
                spread: 0,
                color: palette.shadow,
            }
            .as_shape(rect, radius),
        );
        ui.painter().rect_filled(rect, radius, palette.active_fill);
        ui.painter().rect_stroke(
            rect,
            radius,
            Stroke::new(1.0_f32, palette.active_border),
            StrokeKind::Inside,
        );
        let accent = egui::Rect::from_min_max(
            pos2(rect.left() + 10.0, rect.bottom() - 3.5),
            pos2(rect.right() - 10.0, rect.bottom() - 1.5),
        );
        ui.painter()
            .rect_filled(accent, CornerRadius::same(1), palette.accent);
    } else if hovered {
        ui.painter().rect_filled(rect, radius, palette.hover_fill);
    }

    ui.painter().galley(
        pos2(rect.left() + 12.0, rect.center().y - galley.size().y / 2.0),
        galley,
        text_color,
    );

    let close_clicked = close_response.clicked();
    if close_clicked || close_response.hovered() {
        ui.painter()
            .rect_filled(close_rect, CornerRadius::same(5), palette.icon_hover_fill);
    }
    if active || hovered || close_response.hovered() {
        let color = if close_response.hovered() {
            palette.active_text
        } else {
            palette.icon
        };
        let center = close_rect.center();
        let arm = 3.2;
        let stroke = Stroke::new(1.5_f32, color);
        ui.painter()
            .line_segment([center + vec2(-arm, -arm), center + vec2(arm, arm)], stroke);
        ui.painter()
            .line_segment([center + vec2(-arm, arm), center + vec2(arm, -arm)], stroke);
    }
    close_response.on_hover_text(if last_tab {
        "清空最后一个标签页 (Cmd + W)"
    } else {
        "关闭标签页 (Cmd + W)"
    });

    TabAction {
        response,
        close_clicked,
    }
}

fn new_tab_button(ui: &mut egui::Ui, palette: &TabPalette) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(28.0, TAB_HEIGHT), Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(TAB_RADIUS), palette.hover_fill);
    }
    let color = if response.hovered() {
        palette.active_text
    } else {
        palette.icon
    };
    let center = rect.center();
    let arm = 4.5;
    let stroke = Stroke::new(1.5_f32, color);
    ui.painter()
        .line_segment([center + vec2(-arm, 0.0), center + vec2(arm, 0.0)], stroke);
    ui.painter()
        .line_segment([center + vec2(0.0, -arm), center + vec2(0.0, arm)], stroke);
    response.on_hover_text("新增标签页 (Cmd + T)")
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ToolbarButtonKind {
    Primary,
    Quiet,
}

fn toolbar_button(
    ui: &mut egui::Ui,
    label: &str,
    kind: ToolbarButtonKind,
    enabled: bool,
) -> egui::Response {
    let dark = ui.visuals().dark_mode;
    let text_color = if dark {
        Color32::from_rgb(236, 238, 241)
    } else {
        Color32::from_rgb(47, 51, 58)
    };
    let (idle, hover, active) = match kind {
        ToolbarButtonKind::Primary => {
            if dark {
                (
                    Color32::from_rgb(47, 125, 225),
                    Color32::from_rgb(62, 141, 242),
                    Color32::from_rgb(38, 108, 200),
                )
            } else {
                (
                    Color32::from_rgb(10, 132, 255),
                    Color32::from_rgb(0, 119, 238),
                    Color32::from_rgb(0, 105, 214),
                )
            }
        }
        ToolbarButtonKind::Quiet => {
            if dark {
                (
                    Color32::TRANSPARENT,
                    Color32::from_rgb(58, 62, 69),
                    Color32::from_rgb(69, 74, 82),
                )
            } else {
                (
                    Color32::TRANSPARENT,
                    Color32::from_rgb(231, 234, 239),
                    Color32::from_rgb(220, 224, 230),
                )
            }
        }
    };
    let text = if kind == ToolbarButtonKind::Primary {
        RichText::new(label)
            .size(13.0)
            .strong()
            .color(Color32::WHITE)
    } else {
        RichText::new(label).size(13.0)
    };

    ui.scope(|ui| {
        let visuals = ui.visuals_mut();
        let weak_text = visuals.weak_text_color();
        let panel_fill = visuals.panel_fill;
        for widget in [
            &mut visuals.widgets.inactive,
            &mut visuals.widgets.hovered,
            &mut visuals.widgets.active,
        ] {
            widget.corner_radius = CornerRadius::same(7);
            widget.bg_stroke = Stroke::NONE;
            widget.expansion = 0.0;
        }
        visuals.widgets.inactive.weak_bg_fill = idle;
        visuals.widgets.hovered.weak_bg_fill = hover;
        visuals.widgets.active.weak_bg_fill = active;
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, text_color);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, text_color);
        visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, text_color);
        visuals.widgets.noninteractive.weak_bg_fill = panel_fill;
        visuals.widgets.noninteractive.bg_stroke = Stroke::NONE;
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, weak_text);

        ui.add_enabled(
            enabled,
            egui::Button::new(text)
                .min_size(vec2(0.0, 26.0))
                .corner_radius(7),
        )
    })
    .inner
}

fn toolbar_separator(ui: &mut egui::Ui) {
    let color = if ui.visuals().dark_mode {
        Color32::from_rgb(63, 68, 76)
    } else {
        Color32::from_rgb(217, 221, 227)
    };
    let (rect, _) = ui.allocate_exact_size(vec2(9.0, 26.0), Sense::hover());
    let x = rect.center().x;
    ui.painter().line_segment(
        [
            pos2(x, rect.center().y - 9.0),
            pos2(x, rect.center().y + 9.0),
        ],
        Stroke::new(1.0_f32, color),
    );
}

#[derive(Default)]
pub struct JsonToolApp {
    tabs: Tabs,
    session_path: Option<std::path::PathBuf>,
    notice: Option<Notice>,
    search: SearchState,
    pending_selection: Option<Range<usize>>,
    line_numbers: editor::LineNumberCache,
    match_cursor: editor::MatchCursorCache,
    folds: HashMap<u64, FoldState>,
    folded_text: String,
    editor_generation: u64,
    fold_markers: Vec<FoldMarker>,
    fold_view_tab: Option<u64>,
    fold_view_dirty: bool,
}

#[derive(Clone, PartialEq)]
struct SearchCacheKey {
    tab_id: u64,
    revision: u64,
    query: String,
    case_sensitive: bool,
}

struct SearchState {
    open: bool,
    replace_mode: bool,
    query: String,
    replacement: String,
    case_sensitive: bool,
    matches: Vec<Range<usize>>,
    current: Option<usize>,
    cache_key: Option<SearchCacheKey>,
    focus_query: bool,
}

impl Default for SearchState {
    fn default() -> Self {
        Self {
            open: false,
            replace_mode: false,
            query: String::new(),
            replacement: String::new(),
            case_sensitive: true,
            matches: Vec::new(),
            current: None,
            cache_key: None,
            focus_query: false,
        }
    }
}

struct Notice {
    text: String,
    is_error: bool,
}

impl Notice {
    fn success(text: &str) -> Self {
        Self {
            text: text.to_owned(),
            is_error: false,
        }
    }

    fn error(text: String) -> Self {
        Self {
            text,
            is_error: true,
        }
    }
}

impl JsonToolApp {
    pub fn new(creation_context: &eframe::CreationContext<'_>) -> Self {
        #[cfg(target_os = "macos")]
        crate::documents::attach(&creation_context.egui_ctx);
        fonts::configure(&creation_context.egui_ctx);
        let mut app = Self::default();
        if let Some(home) = std::env::var_os("HOME") {
            let path = std::path::PathBuf::from(home)
                .join("Library/Application Support/io.github.dhshenc.json-text-tool/session.json");
            match crate::session::load(&path) {
                Ok((tabs, folds)) => {
                    app.tabs = tabs;
                    app.folds = folds;
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    app.notice = Some(Notice::error(format!("上次会话读取失败：{error}")));
                }
            }
            app.session_path = Some(path);
        }
        app
    }

    fn open_document(&mut self, path: &std::path::Path) {
        let path = path.canonicalize().unwrap_or_else(|_| path.to_owned());
        if let Some(id) = self.tabs.file_tab(&path) {
            self.activate_tab(id);
            self.pending_selection = None;
            return;
        }
        match std::fs::read_to_string(&path) {
            Ok(mut text) => {
                if text.starts_with('\u{feff}') {
                    text.drain(..3);
                }
                if self.tabs.active_tab().path().is_some() || !self.workspace().text().is_empty() {
                    self.add_tab();
                }
                self.tabs
                    .associate_file(self.tabs.active_id(), path.clone());
                self.workspace_mut().set_text(text);
                self.clear_active_folds();
                self.pending_selection = None;
                self.refresh_search();
                self.notice = Some(Notice::success(&format!("已打开 {}", path.display())));
            }
            Err(error) => {
                self.notice = Some(Notice::error(format!(
                    "无法打开 {}：{error}",
                    path.display()
                )))
            }
        }
    }

    fn save_document(&mut self) {
        #[cfg(target_os = "macos")]
        if let Some(path) = self
            .tabs
            .active_tab()
            .path()
            .map(std::path::Path::to_owned)
            .or_else(crate::documents::choose_destination)
        {
            self.save_to(&path);
        }
    }

    #[cfg(target_os = "macos")]
    fn save_to(&mut self, path: &std::path::Path) {
        let target = path.canonicalize().unwrap_or_else(|_| path.to_owned());
        let id = self.tabs.active_id();
        if self.tabs.file_tab(&target).is_some_and(|other| other != id) {
            self.notice = Some(Notice::error(
                "该文件已在其他标签页打开，请选择其他文件名".into(),
            ));
            return;
        }
        match crate::documents::write(&target, self.workspace().text()) {
            Ok(()) => {
                let path = target.canonicalize().unwrap_or(target);
                self.notice = Some(Notice::success(&format!("已保存 {}", path.display())));
                self.tabs.associate_file(id, path);
            }
            Err(error) => self.notice = Some(Notice::error(format!("保存失败：{error}"))),
        }
    }

    fn workspace(&self) -> &Workspace {
        self.tabs.active_workspace()
    }

    fn workspace_mut(&mut self) -> &mut Workspace {
        self.tabs.active_workspace_mut()
    }

    fn open_search(&mut self, replace: bool) {
        self.search.open = true;
        self.search.replace_mode = replace;
        self.search.focus_query = true;
        self.reset_search_match();
    }

    fn close_search(&mut self) {
        self.search.open = false;
        self.search.replace_mode = false;
        self.search.current = None;
        self.pending_selection = None;
    }

    fn refresh_search(&mut self) {
        if !self.search.open {
            return;
        }
        if self.search.query.is_empty() {
            self.search.matches.clear();
            self.search.current = None;
            self.search.cache_key = None;
            return;
        }

        let key = SearchCacheKey {
            tab_id: self.tabs.active_id(),
            revision: self.workspace().revision(),
            query: self.search.query.clone(),
            case_sensitive: self.search.case_sensitive,
        };
        if self.search.cache_key.as_ref() != Some(&key) {
            self.search.matches = search::find_matches(
                self.workspace().text(),
                &self.search.query,
                self.search.case_sensitive,
            );
            self.search.cache_key = Some(key);
            self.search.current = None;
        }

        if self.search.matches.is_empty() {
            self.search.current = None;
        } else if let Some(current) = self.search.current {
            self.search.current = Some(current.min(self.search.matches.len() - 1));
        }
    }

    fn reset_search_match(&mut self) {
        self.refresh_search();
        self.search.current = if self.search.matches.is_empty() {
            None
        } else {
            Some(0)
        };
        self.select_current_match();
    }

    fn select_current_match(&mut self) {
        self.pending_selection = self
            .search
            .current
            .map(|current| self.search.matches[current].clone());
    }

    fn find_next(&mut self) {
        if !self.search.open {
            return;
        }
        self.refresh_search();
        if self.search.matches.is_empty() {
            return;
        }
        self.search.current = Some(match self.search.current {
            None => 0,
            Some(current) => (current + 1) % self.search.matches.len(),
        });
        self.select_current_match();
    }

    fn find_previous(&mut self) {
        if !self.search.open {
            return;
        }
        self.refresh_search();
        if self.search.matches.is_empty() {
            return;
        }
        self.search.current = Some(match self.search.current {
            None => self.search.matches.len() - 1,
            Some(current) => (current + self.search.matches.len() - 1) % self.search.matches.len(),
        });
        self.select_current_match();
    }

    fn replace_current(&mut self) {
        if !self.search.open {
            return;
        }
        self.refresh_search();
        let Some(current) = self.search.current else {
            return;
        };
        let range = self.search.matches[current].clone();
        let original_start = range.start;
        let replacement = self.search.replacement.clone();
        let replacement_len = replacement.len();
        let had_folds = self.has_fold_regions();
        let updated = search::replace_range(self.workspace().text(), range, &replacement);
        self.workspace_mut().set_text(updated);
        self.refresh_folds_after_change(had_folds);
        self.refresh_search();
        self.search.current = if self.search.matches.is_empty() {
            None
        } else {
            let next_start = original_start + replacement_len;
            Some(
                self.search
                    .matches
                    .iter()
                    .position(|match_range| match_range.start >= next_start)
                    .unwrap_or(0),
            )
        };
        self.select_current_match();
    }

    fn replace_all(&mut self) {
        if !self.search.open {
            return;
        }
        self.refresh_search();
        if self.search.query.is_empty() {
            return;
        }
        let updated = search::replace_all(
            self.workspace().text(),
            &self.search.query,
            &self.search.replacement,
            self.search.case_sensitive,
        );
        if updated != self.workspace().text() {
            let had_folds = self.has_fold_regions();
            self.workspace_mut().set_text(updated);
            self.refresh_folds_after_change(had_folds);
        }
        self.refresh_search();
        self.search.current = None;
        self.pending_selection = None;
    }

    fn refresh_fold_view(&mut self) {
        let tab_id = self.tabs.active_id();
        if !self.fold_view_dirty && self.fold_view_tab == Some(tab_id) {
            return;
        }
        let state = self.folds.entry(tab_id).or_default();
        let view = state.view(self.tabs.active_workspace().text());
        let active = state.is_active();
        self.fold_markers = view.markers;
        if active {
            self.folded_text = view.text.into_owned();
        } else {
            self.folded_text.clear();
        }
        self.fold_view_tab = Some(tab_id);
        self.fold_view_dirty = false;
    }

    fn mark_folds_dirty(&mut self) {
        self.fold_view_dirty = true;
    }

    fn rebuild_active_folds(&mut self) {
        let tab_id = self.tabs.active_id();
        let state = self.folds.entry(tab_id).or_default();
        state.rebuild(self.tabs.active_workspace().text());
        self.mark_folds_dirty();
    }

    fn clear_active_folds(&mut self) {
        let tab_id = self.tabs.active_id();
        if let Some(state) = self.folds.get_mut(&tab_id) {
            state.clear();
        }
        self.mark_folds_dirty();
    }

    fn has_fold_regions(&self) -> bool {
        self.folds
            .get(&self.tabs.active_id())
            .is_some_and(|state| !state.regions().is_empty())
    }

    fn folds_active(&self) -> bool {
        self.folds
            .get(&self.tabs.active_id())
            .is_some_and(FoldState::is_active)
    }

    fn fold_generation(&self) -> u64 {
        self.folds
            .get(&self.tabs.active_id())
            .map_or(0, FoldState::generation)
    }

    fn refresh_folds_after_change(&mut self, had_folds: bool) {
        if !had_folds {
            self.mark_folds_dirty();
            return;
        }
        if self.workspace().document().is_some() {
            self.rebuild_active_folds();
        } else {
            self.clear_active_folds();
        }
    }

    fn add_tab(&mut self) -> u64 {
        self.notice = None;
        let id = self.tabs.add_tab();
        self.refresh_search();
        self.mark_folds_dirty();
        id
    }

    fn activate_tab(&mut self, id: u64) {
        if self.tabs.activate(id) {
            self.notice = None;
            self.refresh_search();
            self.mark_folds_dirty();
        }
    }

    fn close_tab(&mut self, id: u64) -> bool {
        let last_tab = self.tabs.len() == 1;
        let closed = self.tabs.close_tab(id);
        if closed {
            self.notice = None;
            self.folds.remove(&id);
            if last_tab {
                self.search = SearchState::default();
                self.pending_selection = None;
                self.line_numbers = Default::default();
                self.match_cursor = Default::default();
                self.editor_generation = self.editor_generation.wrapping_add(1);
            }
            self.refresh_search();
            self.mark_folds_dirty();
        }
        closed
    }

    fn step_tab(&mut self, offset: isize) {
        let ids: Vec<u64> = self.tabs.iter().map(|tab| tab.id()).collect();
        let active = self.tabs.active_id();
        let Some(index) = ids.iter().position(|id| *id == active) else {
            return;
        };
        let next = (index as isize + offset).rem_euclid(ids.len() as isize) as usize;
        self.activate_tab(ids[next]);
    }

    fn handle_shortcuts(&mut self, context: &egui::Context) {
        for action in shortcuts::consume_actions(context) {
            match action {
                shortcuts::ShortcutAction::NewTab => {
                    self.add_tab();
                }
                shortcuts::ShortcutAction::CloseTab => {
                    let id = self.tabs.active_id();
                    self.close_tab(id);
                }
                shortcuts::ShortcutAction::PreviousTab => self.step_tab(-1),
                shortcuts::ShortcutAction::NextTab => self.step_tab(1),
                shortcuts::ShortcutAction::Save => self.save_document(),
                shortcuts::ShortcutAction::Format => self.format_json(),
                shortcuts::ShortcutAction::Compress => self.compress_json(),
                shortcuts::ShortcutAction::Copy => self.copy_current_text(context),
                shortcuts::ShortcutAction::CopyMinified => self.copy_minified(context),
                shortcuts::ShortcutAction::Escape => self.escape_json(),
                shortcuts::ShortcutAction::Unescape => self.unescape_json(),
                shortcuts::ShortcutAction::CollapseAll => self.collapse_all(),
                shortcuts::ShortcutAction::ExpandAll => self.expand_all(),
                shortcuts::ShortcutAction::Find => self.open_search(false),
                shortcuts::ShortcutAction::Replace => self.open_search(true),
                shortcuts::ShortcutAction::FindNext => self.find_next(),
                shortcuts::ShortcutAction::FindPrevious => self.find_previous(),
            }
        }
    }

    fn format_json(&mut self) {
        let result = self.workspace_mut().format();
        let formatted = result.is_ok();
        self.notice = match result {
            Ok(()) => Some(Notice::success("格式化完成，可折叠对象或数组")),
            Err(_) => None,
        };
        if formatted {
            self.rebuild_active_folds();
        }
        self.refresh_search();
    }

    fn compress_json(&mut self) {
        let result = self.workspace_mut().compress();
        self.notice = match result {
            Ok(()) => Some(Notice::success("已压缩为单行 JSON")),
            Err(_) => None,
        };
        if result.is_ok() {
            self.clear_active_folds();
        }
        self.refresh_search();
    }

    fn copy_current_text(&mut self, context: &egui::Context) {
        context.copy_text(self.workspace().text().to_owned());
        self.notice = Some(Notice::success("已复制当前文本"));
    }

    fn copy_minified(&mut self, context: &egui::Context) {
        match self.workspace().minified() {
            Ok(minified) => {
                context.copy_text(minified);
                self.notice = Some(Notice::success("已复制压缩后的 JSON，编辑区保持不变"));
            }
            Err(_) => self.notice = None,
        }
    }

    fn escape_json(&mut self) {
        self.workspace_mut().escape();
        self.notice = Some(Notice::success("已将当前文本转义为 JSON 字符串"));
        self.clear_active_folds();
        self.refresh_search();
    }

    fn unescape_json(&mut self) {
        let result = self.workspace_mut().unescape();
        let unescaped = result.is_ok();
        self.notice = match result {
            Ok(()) => Some(Notice::success("已去除 JSON 字符串转义")),
            Err(error) => Some(Notice::error(error.to_string())),
        };
        if unescaped {
            self.clear_active_folds();
        }
        self.refresh_search();
    }

    fn collapse_all(&mut self) {
        if self.search.open {
            self.close_search();
        }
        let tab_id = self.tabs.active_id();
        if let Some(state) = self.folds.get_mut(&tab_id) {
            state.collapse_all();
            if state.is_active() {
                self.notice = Some(Notice::success("已折叠全部区域（视图只读）"));
            }
        }
        self.mark_folds_dirty();
    }

    fn expand_all(&mut self) {
        let tab_id = self.tabs.active_id();
        if let Some(state) = self.folds.get_mut(&tab_id) {
            state.expand_all();
        }
        self.notice = Some(Notice::success("已展开全部区域"));
        self.mark_folds_dirty();
    }

    fn toggle_fold(&mut self, region: usize) {
        let tab_id = self.tabs.active_id();
        if let Some(state) = self.folds.get_mut(&tab_id) {
            state.toggle(region);
        }
        self.mark_folds_dirty();
    }

    fn toolbar(&mut self, context: &egui::Context) {
        egui::TopBottomPanel::top("toolbar").show(context, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                ui.spacing_mut().button_padding = vec2(9.0, 4.0);

                if toolbar_button(ui, "保存", ToolbarButtonKind::Quiet, true)
                    .on_hover_text("保存当前文件 (Cmd + S)")
                    .clicked()
                {
                    self.save_document();
                }
                if toolbar_button(ui, "格式化", ToolbarButtonKind::Primary, true)
                    .on_hover_text("格式化 (Cmd + Shift + F)")
                    .clicked()
                {
                    self.format_json();
                }
                if toolbar_button(ui, "压缩", ToolbarButtonKind::Quiet, true)
                    .on_hover_text("压缩为单行 (Cmd + Option + M)")
                    .clicked()
                {
                    self.compress_json();
                }
                toolbar_separator(ui);
                if toolbar_button(ui, "复制", ToolbarButtonKind::Quiet, true)
                    .on_hover_text("复制全文 (Cmd + Option + C)")
                    .clicked()
                {
                    self.copy_current_text(context);
                }
                if toolbar_button(ui, "压缩复制", ToolbarButtonKind::Quiet, true)
                    .on_hover_text("压缩复制 (Cmd + Option + Shift + C)")
                    .clicked()
                {
                    self.copy_minified(context);
                }
                toolbar_separator(ui);
                if toolbar_button(ui, "转义", ToolbarButtonKind::Quiet, true)
                    .on_hover_text("转义 (Cmd + Option + E)")
                    .clicked()
                {
                    self.escape_json();
                }
                if toolbar_button(ui, "去转义", ToolbarButtonKind::Quiet, true)
                    .on_hover_text("去转义 (Cmd + Option + U)")
                    .clicked()
                {
                    self.unescape_json();
                }
                toolbar_separator(ui);
                if toolbar_button(ui, "搜索", ToolbarButtonKind::Quiet, true)
                    .on_hover_text("搜索 (Cmd + F)，搜索并替换 (Cmd + H)")
                    .clicked()
                {
                    self.open_search(false);
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let has_folds = self.has_fold_regions();
                    if toolbar_button(ui, "全部展开", ToolbarButtonKind::Quiet, has_folds)
                        .on_hover_text("全部展开 (Cmd + Option + ])")
                        .clicked()
                    {
                        self.expand_all();
                    }
                    if toolbar_button(ui, "全部折叠", ToolbarButtonKind::Quiet, has_folds)
                        .on_hover_text("全部折叠 (Cmd + Option + [)")
                        .clicked()
                    {
                        self.collapse_all();
                    }
                    toolbar_separator(ui);
                });
            });
            ui.add_space(6.0);
        });
    }

    fn tab_bar(&mut self, context: &egui::Context) {
        let palette = TabPalette::from_visuals(&context.style().visuals);
        egui::TopBottomPanel::top("tab-bar")
            .frame(
                egui::Frame::NONE
                    .fill(palette.bar)
                    .inner_margin(Margin::symmetric(8, 5)),
            )
            .show(context, |ui| {
                egui::ScrollArea::horizontal()
                    .id_salt("json-tabs-scroll")
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = vec2(4.0, 0.0);
                            let active_id = self.tabs.active_id();
                            let last_tab = self.tabs.len() == 1;
                            let mut activate = None;
                            let mut close = None;
                            let mut add = false;

                            for tab in self.tabs.iter() {
                                let id = tab.id();
                                let action = tab_widget(
                                    ui,
                                    id,
                                    tab.title(),
                                    id == active_id,
                                    last_tab,
                                    &palette,
                                );
                                if action.close_clicked {
                                    close = Some(id);
                                } else if action.response.clicked() {
                                    activate = Some(id);
                                }
                            }

                            ui.add_space(4.0);
                            if new_tab_button(ui, &palette).clicked() {
                                add = true;
                            }
                            if let Some(id) = activate {
                                self.activate_tab(id);
                            }
                            if let Some(id) = close {
                                self.close_tab(id);
                            }
                            if add {
                                self.add_tab();
                            }
                        });
                    });
            });
    }

    fn search_overlay(&mut self, context: &egui::Context, panel_rect: egui::Rect) {
        if !self.search.open {
            return;
        }

        const WIDTH: f32 = 376.0;
        let dark = context.style().visuals.dark_mode;
        let (fill, stroke, shadow_color) = if dark {
            (
                Color32::from_rgb(39, 42, 47),
                Stroke::new(1.0_f32, Color32::from_rgb(70, 75, 84)),
                Color32::from_black_alpha(96),
            )
        } else {
            (
                Color32::from_rgb(252, 252, 253),
                Stroke::new(1.0_f32, Color32::from_rgb(216, 221, 228)),
                Color32::from_black_alpha(28),
            )
        };
        let position = pos2(
            (panel_rect.right() - WIDTH - 12.0).max(panel_rect.left() + 12.0),
            panel_rect.top() + 8.0,
        );

        egui::Area::new(egui::Id::new("search-overlay"))
            .order(egui::Order::Foreground)
            .fixed_pos(position)
            .show(context, |ui| {
                egui::Frame::NONE
                    .fill(fill)
                    .stroke(stroke)
                    .corner_radius(10)
                    .inner_margin(Margin::same(10))
                    .shadow(egui::epaint::Shadow {
                        offset: [0, 4],
                        blur: 18,
                        spread: 0,
                        color: shadow_color,
                    })
                    .show(ui, |ui| {
                        ui.set_width(WIDTH - 20.0);
                        self.search_controls(ui);
                    });
            });
    }

    fn search_controls(&mut self, ui: &mut egui::Ui) {
        let mut enter_in_search = false;
        ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
        ui.spacing_mut().button_padding = vec2(6.0, 3.0);

        ui.horizontal(|ui| {
            let query = ui.add(
                egui::TextEdit::singleline(&mut self.search.query)
                    .hint_text("查找")
                    .desired_width(140.0)
                    .margin(Margin::symmetric(6, 4))
                    .return_key(None),
            );
            if self.search.focus_query {
                query.request_focus();
                self.search.focus_query = false;
            }
            if query.changed() {
                self.reset_search_match();
            }
            enter_in_search = query.has_focus();

            let has_matches = !self.search.matches.is_empty();
            if ui
                .add_enabled(has_matches, egui::Button::new("↑").small())
                .on_hover_text("上一个匹配 (Cmd + Shift + G)")
                .clicked()
            {
                self.find_previous();
            }
            if ui
                .add_enabled(has_matches, egui::Button::new("↓").small())
                .on_hover_text("下一个匹配 (Cmd + G)")
                .clicked()
            {
                self.find_next();
            }
            if ui
                .selectable_label(self.search.case_sensitive, "Aa")
                .on_hover_text("区分大小写")
                .clicked()
            {
                self.search.case_sensitive = !self.search.case_sensitive;
                self.reset_search_match();
            }
            if ui
                .selectable_label(self.search.replace_mode, "替换")
                .on_hover_text("展开替换 (Cmd + H)")
                .clicked()
            {
                self.search.replace_mode = !self.search.replace_mode;
            }

            let (count, count_color) = if self.search.query.is_empty() {
                (String::new(), ui.visuals().weak_text_color())
            } else if self.search.matches.is_empty() {
                ("无结果".to_owned(), Color32::from_rgb(210, 70, 65))
            } else {
                (
                    format!(
                        "{}/{}",
                        self.search.current.map_or(0, |current| current + 1),
                        self.search.matches.len()
                    ),
                    ui.visuals().weak_text_color(),
                )
            };
            ui.label(RichText::new(count).small().color(count_color));
            if ui
                .add(egui::Button::new("×").small())
                .on_hover_text("关闭搜索")
                .clicked()
            {
                self.close_search();
            }
        });

        if self.search.replace_mode {
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                let replacement = ui.add(
                    egui::TextEdit::singleline(&mut self.search.replacement)
                        .hint_text("替换为")
                        .desired_width(140.0)
                        .margin(Margin::symmetric(6, 4))
                        .return_key(None),
                );
                enter_in_search |= replacement.has_focus();
                let has_matches = !self.search.matches.is_empty();
                if ui
                    .add_enabled(has_matches, egui::Button::new("替换").small())
                    .clicked()
                {
                    self.replace_current();
                }
                if ui
                    .add_enabled(has_matches, egui::Button::new("全部替换").small())
                    .clicked()
                {
                    self.replace_all();
                }
            });
        }

        if enter_in_search && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
            if ui.input(|input| input.modifiers.shift) {
                self.find_previous();
            } else {
                self.find_next();
            }
        }
        if ui.input(|input| input.key_pressed(egui::Key::Escape)) {
            self.close_search();
        }
    }

    fn editor(&mut self, context: &egui::Context) {
        egui::CentralPanel::default().show(context, |ui| {
            self.refresh_fold_view();
            let tab_id = self.tabs.active_id();
            let fold_active = self.folds_active() && !self.search.open;
            let editor_id = editor::editor_id(tab_id).with(self.editor_generation);
            let pending = self.pending_selection.take();
            if let Some(range) = pending.clone() {
                editor::select_text(context, editor_id, self.workspace().text(), range);
            }

            let panel_rect = ui.max_rect();
            self.search_overlay(context, panel_rect);
            ui.add_space(6.0);

            ui.push_id(tab_id, |ui| {
                let viewport_height = ui.available_height();
                let row_height = ui.text_style_height(&egui::TextStyle::Monospace);
                let desired_rows = (viewport_height / row_height).floor().max(1.0) as usize;
                let view_line_count = if fold_active {
                    self.folded_text.split('\n').count()
                } else {
                    self.workspace().line_count()
                };
                let gutter = editor::gutter_width(view_line_count);

                egui::ScrollArea::vertical()
                    .id_salt(("editor-scroll", self.editor_generation, tab_id))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let had_folds = self.has_fold_regions();
                        let editor_width = ui.available_width();
                        let mut edited = false;
                        let output = if fold_active {
                            egui::TextEdit::multiline(&mut self.folded_text)
                                .code_editor()
                                .id(editor_id)
                                .interactive(false)
                                .desired_width(editor_width)
                                .desired_rows(desired_rows)
                                .margin(Margin {
                                    left: gutter as i8 + 8,
                                    right: 4,
                                    top: 2,
                                    bottom: 2,
                                })
                                .show(ui)
                        } else {
                            let output = egui::TextEdit::multiline(self.workspace_mut().text_mut())
                                .code_editor()
                                .id(editor_id)
                                .desired_width(editor_width)
                                .desired_rows(desired_rows)
                                .margin(Margin {
                                    left: gutter as i8 + 8,
                                    right: 4,
                                    top: 2,
                                    bottom: 2,
                                })
                                .hint_text("粘贴或输入 JSON")
                                .hint_text_font(egui::FontId::proportional(13.0))
                                .show(ui);
                            edited = output.response.changed();
                            output
                        };
                        if edited {
                            self.workspace_mut().reparse();
                            self.notice = None;
                            self.refresh_folds_after_change(had_folds);
                            self.refresh_fold_view();
                            self.refresh_search();
                        }
                        let revision = self.workspace().revision();
                        let fold_generation = self.fold_generation();

                        if let Some(range) = pending {
                            editor::scroll_to_match(ui, &output, self.workspace().text(), range);
                        }
                        if self.search.open && !fold_active {
                            if let Some(current) = self.search.current {
                                let range = self.search.matches[current].clone();
                                let text = self.tabs.active_workspace().text();
                                editor::paint_match_overlay(
                                    ui,
                                    &output,
                                    tab_id,
                                    revision,
                                    text,
                                    range,
                                    &mut self.match_cursor,
                                );
                            }
                        }
                        let markers: &[FoldMarker] = if self.search.open {
                            &[]
                        } else {
                            &self.fold_markers
                        };
                        let clicked = editor::paint_line_numbers(
                            ui,
                            &output,
                            &editor::GutterView {
                                tab_id,
                                revision,
                                fold_generation,
                                folded: fold_active,
                                left_margin: gutter + 8.0,
                                markers,
                            },
                            &mut self.line_numbers,
                        );
                        if let Some(region) = clicked {
                            self.toggle_fold(region);
                        }
                    });
            });
        });
    }

    fn status_bar(&mut self, context: &egui::Context) {
        egui::TopBottomPanel::bottom("status-bar").show(context, |ui| {
            ui.add_space(6.0);
            let (message, color) = if let Some(error) = self.workspace().error() {
                (error.to_string(), Color32::from_rgb(210, 70, 65))
            } else if let Some(notice) = &self.notice {
                let color = if notice.is_error {
                    Color32::from_rgb(210, 70, 65)
                } else {
                    Color32::from_rgb(45, 145, 85)
                };
                (notice.text.clone(), color)
            } else if self.workspace().text().trim().is_empty() {
                ("请输入 JSON 文本".to_owned(), Color32::GRAY)
            } else {
                ("JSON 有效".to_owned(), Color32::from_rgb(45, 145, 85))
            };
            ui.horizontal(|ui| {
                ui.label(RichText::new(message).color(color));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if self.folds_active() && !self.search.open {
                        ui.label(
                            RichText::new("折叠视图 · 只读")
                                .small()
                                .color(ui.visuals().weak_text_color()),
                        );
                    }
                });
            });
            ui.add_space(6.0);
        });
    }
}

impl eframe::App for JsonToolApp {
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if let Some(path) = &self.session_path {
            if let Err(error) = crate::session::save(path, &self.tabs, &self.folds) {
                eprintln!("保存会话失败：{error}");
            }
        }
    }

    fn update(&mut self, context: &egui::Context, _frame: &mut eframe::Frame) {
        #[cfg(target_os = "macos")]
        for path in crate::documents::take_pending() {
            self.open_document(&path);
        }
        self.handle_shortcuts(context);
        self.toolbar(context);
        self.tab_bar(context);
        self.status_bar(context);
        self.editor(context);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::OutputCommand;

    #[test]
    #[cfg(target_os = "macos")]
    fn saving_and_reopening_files_preserves_tab_identity_and_drafts() {
        let dir = std::env::temp_dir().join(format!("json-file-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("示例.json");
        let mut app = app_with_text("{ unfinished");
        app.save_to(&path);
        assert_eq!(app.tabs.active_tab().title(), "示例.json");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "{ unfinished");
        app.workspace_mut().set_text("[1]".into());
        let first = app.tabs.active_id();
        app.add_tab();
        app.open_document(&path);
        assert_eq!(app.tabs.active_id(), first);
        assert_eq!(app.tabs.len(), 2);
        assert_eq!(app.workspace().text(), "[1]");
        app.save_document();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "[1]");
        let session = dir.join("session.json");
        crate::session::save(&session, &app.tabs, &app.folds).unwrap();
        (app.tabs, app.folds) = crate::session::load(&session).unwrap();
        app.open_document(&path);
        assert_eq!(app.tabs.active_id(), first);
        assert_eq!(app.tabs.len(), 2);
        assert_eq!(app.tabs.active_tab().title(), "示例.json");
        std::fs::remove_dir_all(dir).unwrap();
    }

    fn copied_text(context: &egui::Context) -> Vec<String> {
        context.output(|output| {
            output
                .commands
                .iter()
                .filter_map(|command| match command {
                    OutputCommand::CopyText(text) => Some(text.clone()),
                    _ => None,
                })
                .collect()
        })
    }

    fn app_with_text(text: &str) -> JsonToolApp {
        let mut app = JsonToolApp::default();
        app.workspace_mut().set_text(text.to_owned());
        app
    }

    #[test]
    fn copy_emits_exact_editor_text_even_for_invalid_json() {
        let mut app = app_with_text("{broken");
        let context = egui::Context::default();

        app.copy_current_text(&context);

        assert_eq!(copied_text(&context), vec!["{broken"]);
        assert_eq!(app.workspace().text(), "{broken");
    }

    #[test]
    fn compact_copy_emits_minified_text_and_preserves_the_editor() {
        let mut app = app_with_text("{ \"a\": 1 }");
        let context = egui::Context::default();

        app.copy_minified(&context);

        assert_eq!(copied_text(&context), vec!["{\"a\":1}"]);
        assert_eq!(app.workspace().text(), "{ \"a\": 1 }");
    }

    #[test]
    fn copy_emits_the_empty_editor_text() {
        let mut app = JsonToolApp::default();
        let context = egui::Context::default();

        app.copy_current_text(&context);

        assert_eq!(copied_text(&context), vec![""]);
    }

    #[test]
    fn failed_compact_copy_emits_no_clipboard_command() {
        let mut app = app_with_text("[1,");
        let context = egui::Context::default();

        app.copy_minified(&context);

        assert!(copied_text(&context).is_empty());
        assert_eq!(app.workspace().text(), "[1,");
    }

    #[test]
    fn format_builds_regions_and_collapse_shows_a_read_only_summary() {
        let mut app = app_with_text(r#"{"items":[1,2],"nested":{"text":"x"}}"#);
        app.format_json();

        assert!(app.has_fold_regions());
        assert!(app.workspace().text().lines().count() > 4);

        app.collapse_all();
        app.refresh_fold_view();

        assert!(app.folds_active());
        assert!(app.folded_text.contains('…'));
        assert_eq!(app.folded_text.lines().count(), 4);

        app.expand_all();
        app.refresh_fold_view();

        assert!(!app.folds_active());
        assert!(app.folded_text.is_empty());
    }

    #[test]
    fn compress_flattens_the_text_and_clears_folds() {
        let mut app = app_with_text(r#"{"items":[1,2]}"#);
        app.format_json();
        app.collapse_all();
        assert!(app.folds_active());

        app.compress_json();

        assert_eq!(app.workspace().text(), r#"{"items":[1,2]}"#);
        assert!(!app.has_fold_regions());
        assert!(!app.folds_active());
        assert!(app.notice.as_ref().is_some_and(|notice| !notice.is_error));
    }

    #[test]
    fn folds_are_isolated_by_tab() {
        let mut app = app_with_text(r#"{"a":[1]}"#);
        app.format_json();
        app.collapse_all();
        let first = app.tabs.active_id();

        let second = app.add_tab();
        app.workspace_mut().set_text(r#"{"b":[2]}"#.to_owned());
        app.format_json();
        assert!(!app.folds_active());

        app.activate_tab(first);
        app.refresh_fold_view();
        assert!(app.folds_active());
        assert!(app.folded_text.contains('…'));

        app.activate_tab(second);
        assert!(!app.folds_active());
    }

    #[test]
    fn collapse_closes_search_before_replacing_the_full_text_view() {
        let mut app = app_with_text(r#"{"a":[1]}"#);
        app.format_json();
        app.open_search(false);
        assert!(app.search.open);

        app.collapse_all();

        assert!(!app.search.open);
        assert!(app.folds_active());
    }

    #[test]
    fn search_field_keeps_focus_when_opened_from_the_editor() {
        let mut app = app_with_text("cat");
        app.open_search(false);

        let context = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(800.0, 600.0));
        let run_frame = |app: &mut JsonToolApp, events| {
            let _ = context.run(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |context| app.editor(context),
            );
        };

        run_frame(&mut app, Vec::new());
        run_frame(&mut app, vec![egui::Event::Text("cat".to_owned())]);

        assert_eq!(app.search.query, "cat");
        assert_eq!(app.search.matches.len(), 1);
    }

    #[test]
    fn editing_invalidates_fold_regions_in_the_editor_ui() {
        let mut app = app_with_text(r#"{"a":[1,2]}"#);
        app.format_json();
        assert!(app.has_fold_regions());

        let context = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(800.0, 600.0));
        let run_frame = |app: &mut JsonToolApp, events| {
            let _ = context.run(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |context| app.editor(context),
            );
        };

        run_frame(&mut app, Vec::new());
        let pointer = egui::pos2(400.0, 200.0);
        run_frame(
            &mut app,
            vec![
                egui::Event::PointerMoved(pointer),
                egui::Event::PointerButton {
                    pos: pointer,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
                egui::Event::PointerButton {
                    pos: pointer,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        let before = app.workspace().text().to_owned();
        run_frame(&mut app, vec![egui::Event::Text("\"".to_owned())]);

        assert_ne!(app.workspace().text(), before);
        assert!(app.workspace().error().is_some());
        assert!(!app.has_fold_regions());
        run_frame(&mut app, Vec::new());
        assert!(app.fold_markers.is_empty());
    }

    #[test]
    fn invalid_edits_drop_stale_fold_regions() {
        let mut app = app_with_text(r#"{"a":[1]}"#);
        app.format_json();
        assert!(app.has_fold_regions());

        app.workspace_mut().set_text("{".to_owned());
        app.refresh_folds_after_change(true);

        assert!(!app.has_fold_regions());
        assert!(!app.folds_active());
    }

    #[test]
    fn unescape_action_updates_the_editor_and_reports_success() {
        let mut app = app_with_text(r#""{\"a\":1}""#);

        app.unescape_json();

        assert_eq!(app.workspace().text(), r#"{"a":1}"#);
        assert!(app.notice.as_ref().is_some_and(|notice| !notice.is_error));
    }

    #[test]
    fn unescape_action_preserves_non_string_input_and_reports_an_error() {
        let mut app = app_with_text("{}");

        app.unescape_json();

        assert_eq!(app.workspace().text(), "{}");
        assert!(app.notice.as_ref().is_some_and(|notice| notice.is_error));
    }

    #[test]
    fn adding_and_switching_tabs_preserves_workspaces_and_clears_notices() {
        let mut app = app_with_text("{ \"a\": 1 }");
        app.format_json();
        let formatted_a = app.workspace().text().to_owned();

        let second = app.add_tab();
        assert_eq!(second, 2);
        assert_eq!(app.workspace().text(), "");
        assert!(app.notice.is_none());

        app.workspace_mut().set_text("{ \"b\": 2 }".to_owned());
        app.format_json();
        let formatted_b = app.workspace().text().to_owned();

        app.activate_tab(1);
        assert_eq!(app.workspace().text(), formatted_a);
        assert!(app.notice.is_none());

        app.escape_json();
        let escaped_a = app.workspace().text().to_owned();
        app.activate_tab(second);
        assert_eq!(app.workspace().text(), formatted_b);
        assert!(app.notice.is_none());

        app.activate_tab(1);
        assert_eq!(app.workspace().text(), escaped_a);
    }

    #[test]
    fn closing_tabs_clears_notices_and_resets_the_last_tab() {
        let mut app = app_with_text("null");
        let second = app.add_tab();
        app.notice = Some(Notice::success("测试"));

        assert!(app.close_tab(second));
        assert_eq!(app.tabs.active_id(), 1);
        assert!(app.notice.is_none());

        assert!(app.close_tab(1));
        assert_eq!(app.tabs.len(), 1);
        assert_eq!(app.workspace().text(), "");
    }

    fn run_ui_frame<R>(
        context: &egui::Context,
        screen: egui::Rect,
        events: Vec<egui::Event>,
        mut show: impl FnMut(&mut egui::Ui) -> R,
    ) -> R {
        let mut result = None;
        let _ = context.run(
            egui::RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            },
            |context| {
                egui::CentralPanel::default().show(context, |ui| {
                    result = Some(show(ui));
                });
            },
        );
        result.unwrap()
    }

    fn click_events(pos: egui::Pos2) -> Vec<egui::Event> {
        vec![
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::default(),
            },
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::default(),
            },
        ]
    }

    #[test]
    fn search_navigation_cycles_and_emits_byte_selections() {
        let mut app = app_with_text("one two one");
        app.open_search(false);
        app.search.query = "one".to_owned();
        app.reset_search_match();

        assert_eq!(app.search.matches.len(), 2);
        assert_eq!(app.search.current, Some(0));
        assert_eq!(app.pending_selection, Some(0..3));

        app.find_next();
        assert_eq!(app.search.current, Some(1));
        assert_eq!(app.pending_selection, Some(8..11));

        app.find_next();
        assert_eq!(app.search.current, Some(0));
        app.find_previous();
        assert_eq!(app.search.current, Some(1));
    }

    #[test]
    fn search_recalculates_for_text_and_active_tab_changes() {
        let mut app = app_with_text("alpha");
        app.open_search(false);
        app.search.query = "alpha".to_owned();
        app.reset_search_match();
        assert_eq!(app.search.matches, vec![0..5]);

        let second = app.add_tab();
        app.workspace_mut().set_text("beta alpha".to_owned());
        app.refresh_search();
        assert_eq!(app.search.matches, vec![5..10]);

        app.activate_tab(1);
        assert_eq!(app.search.matches, vec![0..5]);
        app.activate_tab(second);
        assert_eq!(app.search.matches, vec![5..10]);
    }

    #[test]
    fn replace_current_and_replace_all_update_text_and_matches() {
        let mut app = app_with_text("cat cat");
        app.open_search(true);
        app.search.query = "cat".to_owned();
        app.search.replacement = "dog".to_owned();
        app.reset_search_match();

        app.replace_current();
        assert_eq!(app.workspace().text(), "dog cat");
        assert_eq!(app.search.matches, vec![4..7]);
        assert_eq!(app.search.current, Some(0));
        assert_eq!(app.pending_selection, Some(4..7));

        app.replace_all();
        assert_eq!(app.workspace().text(), "dog dog");
        assert!(app.search.matches.is_empty());
        assert_eq!(app.search.current, None);
    }

    #[test]
    fn empty_search_replacement_preserves_text() {
        let mut app = app_with_text("null");
        app.open_search(true);
        app.search.replacement = "changed".to_owned();

        app.replace_all();

        assert_eq!(app.workspace().text(), "null");
        assert!(app.search.matches.is_empty());
    }

    #[test]
    fn custom_tab_hit_areas_activate_and_close() {
        let context = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(400.0, 80.0));
        let palette = TabPalette::from_visuals(&context.style().visuals);
        let rect = run_ui_frame(&context, screen, Vec::new(), |ui| {
            tab_widget(ui, 1, "标签 1", false, true, &palette)
                .response
                .rect
        });

        let (clicked, close_clicked) =
            run_ui_frame(&context, screen, click_events(rect.center()), |ui| {
                let action = tab_widget(ui, 1, "标签 1", false, true, &palette);
                (action.response.clicked(), action.close_clicked)
            });
        assert!(clicked);
        assert!(!close_clicked);

        let close_pos = pos2(rect.right() - 15.0, rect.center().y);
        let (_, close_clicked) = run_ui_frame(&context, screen, click_events(close_pos), |ui| {
            let action = tab_widget(ui, 1, "标签 1", false, true, &palette);
            (action.response.clicked(), action.close_clicked)
        });
        assert!(close_clicked);
    }

    #[test]
    fn enter_and_shift_enter_navigate_from_the_search_field() {
        let mut app = app_with_text("cat cat");
        app.open_search(false);
        app.search.query = "cat".to_owned();
        app.reset_search_match();
        let context = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(600.0, 100.0));
        let run_frame = |app: &mut JsonToolApp, events| {
            let _ = context.run(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |context| {
                    egui::CentralPanel::default().show(context, |ui| {
                        app.search_controls(ui);
                    });
                },
            );
        };

        run_frame(&mut app, Vec::new());
        run_frame(
            &mut app,
            vec![egui::Event::Key {
                key: egui::Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
        );
        assert_eq!(app.search.current, Some(1));

        run_frame(
            &mut app,
            vec![egui::Event::Key {
                key: egui::Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::SHIFT,
            }],
        );
        assert_eq!(app.search.current, Some(0));
    }

    #[test]
    fn replace_current_skips_matches_inside_the_replacement() {
        let mut app = app_with_text("cat cat");
        app.open_search(true);
        app.search.query = "cat".to_owned();
        app.search.replacement = "catapult".to_owned();
        app.reset_search_match();

        app.replace_current();
        assert_eq!(app.workspace().text(), "catapult cat");
        assert_eq!(app.search.current, Some(1));
        assert_eq!(app.pending_selection, Some(9..12));

        app.replace_current();
        assert_eq!(app.workspace().text(), "catapult catapult");
        assert_eq!(app.search.current, Some(0));
        assert_eq!(app.pending_selection, Some(0..3));
    }

    #[test]
    fn closed_search_ignores_stale_matches() {
        let mut app = app_with_text("cat cat");
        app.open_search(true);
        app.search.query = "cat".to_owned();
        app.reset_search_match();
        app.close_search();

        app.find_next();
        app.replace_current();
        app.replace_all();

        assert_eq!(app.workspace().text(), "cat cat");
        assert_eq!(app.search.current, None);
        assert_eq!(app.pending_selection, None);
    }

    #[test]
    fn relative_tab_steps_wrap_in_both_directions() {
        let mut app = app_with_text("first");
        let second = app.add_tab();
        app.workspace_mut().set_text("second".to_owned());

        app.activate_tab(1);
        app.step_tab(1);
        assert_eq!(app.tabs.active_id(), second);
        assert_eq!(app.workspace().text(), "second");

        app.step_tab(1);
        assert_eq!(app.tabs.active_id(), 1);
        app.step_tab(-1);
        assert_eq!(app.tabs.active_id(), second);
    }

    #[test]
    fn shortcut_events_route_to_tabs_and_search() {
        let mut app = JsonToolApp::default();
        let context = egui::Context::default();
        let event = |key| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND,
        };

        let _ = context.run(
            egui::RawInput {
                events: vec![event(egui::Key::T), event(egui::Key::F)],
                ..Default::default()
            },
            |context| app.handle_shortcuts(context),
        );
        assert_eq!(app.tabs.len(), 2);
        assert!(app.search.open);

        for _ in 0..2 {
            let _ = context.run(
                egui::RawInput {
                    events: vec![event(egui::Key::W)],
                    ..Default::default()
                },
                |context| app.handle_shortcuts(context),
            );
        }
        assert_eq!(app.tabs.len(), 1);
    }

    #[test]
    fn custom_new_tab_button_reports_a_click() {
        let context = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(400.0, 80.0));
        let palette = TabPalette::from_visuals(&context.style().visuals);
        let rect = run_ui_frame(&context, screen, Vec::new(), |ui| {
            new_tab_button(ui, &palette).rect
        });

        let clicked = run_ui_frame(&context, screen, click_events(rect.center()), |ui| {
            new_tab_button(ui, &palette).clicked()
        });
        assert!(clicked);
    }
}
