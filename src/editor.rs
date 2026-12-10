use eframe::egui::{
    self, pos2,
    text::{CCursor, CCursorRange, CursorRange},
    widgets::text_edit::{TextEditOutput, TextEditState},
    Align2, Color32, FontId, Galley, Rect, Stroke, Ui,
};
use json_text_tool::{folding::FoldMarker, search::char_index};
use std::ops::Range;

pub fn editor_id(tab_id: u64) -> egui::Id {
    egui::Id::new(("json-editor", tab_id))
}

pub fn select_text(context: &egui::Context, id: egui::Id, text: &str, range: Range<usize>) {
    let start = char_index(text, range.start);
    let end = char_index(text, range.end);
    let mut state = TextEditState::load(context, id).unwrap_or_default();
    state.cursor.set_char_range(Some(CCursorRange::two(
        CCursor::new(start),
        CCursor::new(end),
    )));
    state.store(context, id);
}

pub fn scroll_to_match(ui: &mut Ui, output: &TextEditOutput, text: &str, range: Range<usize>) {
    let cursor = output
        .galley
        .from_ccursor(CCursor::new(char_index(text, range.start)));
    let rect = output
        .galley
        .pos_from_cursor(&cursor)
        .translate(output.galley_pos.to_vec2());
    ui.scroll_to_rect(rect, Some(egui::Align::Center));
}

pub fn gutter_width(line_count: usize) -> f32 {
    let digits = line_count.max(1).ilog10() + 1;
    (34.0 + digits as f32 * 8.0).min(96.0)
}

pub fn line_numbers_for_rows(row_ends: &[bool]) -> Vec<Option<u32>> {
    let mut line = 1;
    let mut numbers = Vec::with_capacity(row_ends.len());
    for (index, ends_with_newline) in row_ends.iter().enumerate() {
        if index == 0 || row_ends[index - 1] {
            numbers.push(Some(line));
        } else {
            numbers.push(None);
        }
        if *ends_with_newline {
            line += 1;
        }
    }
    numbers
}

#[derive(Default)]
pub struct LineNumberCache {
    tab_id: Option<u64>,
    revision: u64,
    fold_generation: u64,
    folded: bool,
    wrap_width: u32,
    row_count: usize,
    numbers: Vec<Option<u32>>,
}

impl LineNumberCache {
    fn update(
        &mut self,
        tab_id: u64,
        revision: u64,
        fold_generation: u64,
        folded: bool,
        wrap_width: f32,
        galley: &Galley,
    ) {
        let wrap_width = wrap_width.to_bits();
        if self.tab_id == Some(tab_id)
            && self.revision == revision
            && self.fold_generation == fold_generation
            && self.folded == folded
            && self.wrap_width == wrap_width
            && self.row_count == galley.rows.len()
        {
            return;
        }

        let row_ends: Vec<bool> = galley
            .rows
            .iter()
            .map(|row| row.ends_with_newline)
            .collect();
        self.numbers = line_numbers_for_rows(&row_ends);
        self.tab_id = Some(tab_id);
        self.revision = revision;
        self.fold_generation = fold_generation;
        self.folded = folded;
        self.wrap_width = wrap_width;
        self.row_count = galley.rows.len();
    }
}

pub struct GutterView<'a> {
    pub tab_id: u64,
    pub revision: u64,
    pub fold_generation: u64,
    pub folded: bool,
    pub left_margin: f32,
    pub markers: &'a [FoldMarker],
}

pub fn paint_line_numbers(
    ui: &mut Ui,
    output: &TextEditOutput,
    view: &GutterView<'_>,
    cache: &mut LineNumberCache,
) -> Option<usize> {
    let wrap_width = output.text_clip_rect.width();
    cache.update(
        view.tab_id,
        view.revision,
        view.fold_generation,
        view.folded,
        wrap_width,
        &output.galley,
    );

    let visible_clip = output.text_clip_rect.intersect(ui.clip_rect());
    let gutter = Rect::from_min_max(
        pos2(
            output.text_clip_rect.left() - view.left_margin,
            visible_clip.top(),
        ),
        pos2(output.text_clip_rect.left(), visible_clip.bottom()),
    );
    let painter = ui.painter().with_clip_rect(gutter);
    painter.rect_filled(gutter, 0.0, ui.visuals().faint_bg_color);
    painter.vline(
        gutter.right(),
        gutter.y_range(),
        Stroke::new(1.0_f32, ui.visuals().widgets.noninteractive.bg_stroke.color),
    );

    let rows = &output.galley.rows;
    let first_visible =
        rows.partition_point(|row| output.galley_pos.y + row.max_y() < visible_clip.top());
    let first_line = if first_visible < rows.len() {
        cache.numbers[..=first_visible]
            .iter()
            .rev()
            .find_map(|number| *number)
            .unwrap_or(1) as usize
            - 1
    } else {
        usize::MAX
    };
    let mut marker_index = view
        .markers
        .partition_point(|marker| marker.line < first_line);

    let color = ui.visuals().weak_text_color();
    let mut clicked = None;
    for (index, row) in rows.iter().enumerate().skip(first_visible) {
        let top = output.galley_pos.y + row.min_y();
        if top > visible_clip.bottom() {
            break;
        }
        let Some(number) = cache.numbers[index] else {
            continue;
        };
        painter.text(
            pos2(gutter.right() - 6.0, top + row.height() / 2.0),
            Align2::RIGHT_CENTER,
            number.to_string(),
            FontId::monospace(12.0),
            color,
        );

        let line = number as usize - 1;
        while marker_index < view.markers.len() && view.markers[marker_index].line < line {
            marker_index += 1;
        }
        while marker_index < view.markers.len() && view.markers[marker_index].line == line {
            let marker = &view.markers[marker_index];
            let rect = Rect::from_center_size(
                pos2(gutter.left() + 11.0, top + row.height() / 2.0),
                egui::vec2(16.0, 16.0),
            );
            let response = ui
                .interact(
                    rect,
                    ui.id().with(("fold-region", view.tab_id, marker.region)),
                    egui::Sense::click(),
                )
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            if response.hovered() {
                painter.rect_filled(rect, 3.0, ui.visuals().widgets.hovered.bg_fill);
            }
            paint_fold_arrow(
                &painter,
                rect.center(),
                marker.collapsed,
                if response.hovered() {
                    ui.visuals().strong_text_color()
                } else {
                    color
                },
            );
            if response.clicked() {
                clicked = Some(marker.region);
            }
            marker_index += 1;
        }
    }
    clicked
}

fn paint_fold_arrow(painter: &egui::Painter, center: egui::Pos2, collapsed: bool, color: Color32) {
    let points = if collapsed {
        vec![
            center + egui::vec2(-2.5, -4.0),
            center + egui::vec2(-2.5, 4.0),
            center + egui::vec2(4.0, 0.0),
        ]
    } else {
        vec![
            center + egui::vec2(-4.0, -2.5),
            center + egui::vec2(4.0, -2.5),
            center + egui::vec2(0.0, 4.0),
        ]
    };
    painter.add(egui::Shape::convex_polygon(points, color, Stroke::NONE));
}

#[derive(Default)]
pub struct MatchCursorCache {
    key: Option<(u64, u64, Range<usize>)>,
    indices: (usize, usize),
}

impl MatchCursorCache {
    pub fn indices(
        &mut self,
        tab_id: u64,
        revision: u64,
        text: &str,
        range: Range<usize>,
    ) -> (usize, usize) {
        let key = (tab_id, revision, range.clone());
        if self.key.as_ref() != Some(&key) {
            self.indices = (char_index(text, range.start), char_index(text, range.end));
            self.key = Some(key);
        }
        self.indices
    }
}

pub fn paint_match_overlay(
    ui: &mut Ui,
    output: &TextEditOutput,
    tab_id: u64,
    revision: u64,
    text: &str,
    range: Range<usize>,
    cache: &mut MatchCursorCache,
) {
    if range.is_empty() || ui.memory(|memory| memory.has_focus(output.response.id)) {
        return;
    }

    let (start_index, end_index) = cache.indices(tab_id, revision, text, range);
    let start = output.galley.from_ccursor(CCursor::new(start_index));
    let end = output.galley.from_ccursor(CCursor::new(end_index));
    let cursor_range = CursorRange::two(start, end);
    let [min, max] = cursor_range.sorted_cursors();
    let painter = ui.painter().with_clip_rect(output.text_clip_rect);
    let color = Color32::from_rgba_unmultiplied(255, 183, 50, 60);

    for row_index in min.rcursor.row..=max.rcursor.row {
        let row = &output.galley.rows[row_index];
        let left = if row_index == min.rcursor.row {
            row.x_offset(min.rcursor.column)
        } else {
            row.rect.left()
        };
        let right = if row_index == max.rcursor.row {
            row.x_offset(max.rcursor.column)
        } else {
            row.rect.right()
        };
        let rect = Rect::from_min_max(pos2(left, row.min_y()), pos2(right, row.max_y()))
            .translate(output.galley_pos.to_vec2());
        painter.rect_filled(rect, 2.0, color);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn match_cursor_cache_reuses_indices_until_the_text_revision_changes() {
        let mut cache = super::MatchCursorCache::default();
        assert_eq!(cache.indices(1, 1, "a中b", 1..4), (1, 2));
        assert_eq!(cache.indices(1, 1, "abcd", 1..4), (1, 2));
        assert_eq!(cache.indices(1, 2, "abcd", 0..4), (0, 4));
    }

    #[test]
    fn row_line_numbers_skip_soft_wrapped_continuations() {
        assert_eq!(
            super::line_numbers_for_rows(&[true, false, true, false]),
            vec![Some(1), Some(2), None, Some(3)]
        );
        assert_eq!(
            super::line_numbers_for_rows(&[false, false]),
            vec![Some(1), None]
        );
        assert!(super::line_numbers_for_rows(&[]).is_empty());
    }
}
