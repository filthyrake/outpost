use std::{
    cell::{Cell, RefCell},
    path::{Path, PathBuf},
    rc::Rc,
    time::Duration,
};

use gtk::{gdk, gio, glib, pango, prelude::*};
use outpost_editor::{
    completion::{ex_completions, ex_tab_completions, tab_completion, typed_completion_input},
    document::{Document, EditorMode, ModeSelection, presentation_cursor},
    editing::{
        IndentStyle, NewlineAction, PairAction, TableTabAction, cursor_after_character_wrap,
        cursor_after_hard_wrap, dedent_closing_prefix, fence_block_completion,
        hard_wrap_characters, hard_wrap_markdown, is_list_item, newline_action,
        normalize_ordered_lists, pair_action, paired_fence_newline, prebuilt_fence_body_offset,
        should_pair_fence, table_newline, table_tab_action, vim_cursor_after_delete,
        vim_delete_char_range, vim_delete_line_range, vim_linewise_paste,
        vim_linewise_register_text, vim_normal_cursor,
    },
    markdown::{
        MarkdownSpan, SpanKind, active_code_block_range, hidden_markers, parse, presentation_spans,
        table_editing_end, table_layouts,
    },
    settings::{EditorProfile, EditorSettings, ProfileKind, WrapMode},
    storage::{load_utf8, resolve_working_path, save_atomic, starting_directory},
    syntax::{
        CodeLanguage, SyntaxKind, detect_language, fenced_regions, highlight as highlight_syntax,
        language_from_path,
    },
    vim::{ExCommand, VimCommand, VimMode, VimState, distinctive_emacs_sequence, parse_ex_command},
};

const APP_ID: &str = "org.resf.Outpost.Editor";
const TITLEBAR_FIXED_WIDTH: i32 = 244;
const TITLEBAR_TAB_WIDTH: i32 = 132;
const DOCUMENT_SIDE_MARGIN_PX: i32 = 48;
const LIST_BASE_MARGIN_PX: i32 = 68;
const LIST_INDENT_COLUMN_PX: i32 = 6;
const CARET_BOTTOM_SPACE_PX: i32 = 48;
const LINE_NUMBER_GUTTER_WIDTH_PX: i32 = 42;

fn visible_titlebar_tabs(window_width: i32, tab_count: usize) -> usize {
    let available = window_width.saturating_sub(TITLEBAR_FIXED_WIDTH);
    let capacity = (available / TITLEBAR_TAB_WIDTH).max(1) as usize;
    capacity.min(tab_count)
}

fn draw_line_numbers(
    view: &gtk::TextView,
    buffer: &gtk::TextBuffer,
    area: &gtk::DrawingArea,
    context: &gtk::cairo::Context,
) {
    let visible = view.visible_rect();
    let (mut iter, _) = view.line_at_y(visible.y());
    let last_y = visible.y() + visible.height();
    let color = area.style_context().color();
    context.set_source_rgba(
        f64::from(color.red()),
        f64::from(color.green()),
        f64::from(color.blue()),
        f64::from(color.alpha()),
    );
    context.select_font_face(
        "monospace",
        gtk::cairo::FontSlant::Normal,
        gtk::cairo::FontWeight::Normal,
    );
    context.set_font_size(11.0);
    loop {
        let location = view.iter_location(&iter);
        if location.y() > last_y {
            break;
        }
        let number = (iter.line() + 1).to_string();
        let width = context
            .text_extents(&number)
            .map_or(0.0, |extents| extents.width());
        let (_, window_y) =
            view.buffer_to_window_coords(gtk::TextWindowType::Widget, location.x(), location.y());
        context.move_to(
            f64::from(area.width()) - width - 9.0,
            f64::from(window_y + location.height() - 4),
        );
        let _ = context.show_text(&number);
        if !iter.forward_line() || iter.line() >= buffer.line_count() {
            break;
        }
    }
}

fn caret_scroll_margin(viewport_height: i32) -> f64 {
    if viewport_height <= 0 {
        return 0.0;
    }
    (f64::from(CARET_BOTTOM_SPACE_PX) / f64::from(viewport_height)).clamp(0.0, 0.25)
}

fn forwarded_scroll_value(
    value: f64,
    lower: f64,
    upper: f64,
    page_size: f64,
    step_increment: f64,
    delta: f64,
    unit: gdk::ScrollUnit,
) -> f64 {
    let step = if step_increment > 0.0 {
        step_increment
    } else {
        32.0
    };
    let distance = match unit {
        gdk::ScrollUnit::Surface => delta,
        _ => delta * step,
    };
    let maximum = (upper - page_size).max(lower);
    (value + distance).clamp(lower, maximum)
}

fn forward_scroll(adjustment: &gtk::Adjustment, delta: f64, unit: gdk::ScrollUnit) {
    if delta == 0.0 {
        return;
    }
    adjustment.set_value(forwarded_scroll_value(
        adjustment.value(),
        adjustment.lower(),
        adjustment.upper(),
        adjustment.page_size(),
        adjustment.step_increment(),
        delta,
        unit,
    ));
}

fn should_refuse_overwrite(
    requested_new_path: bool,
    path_exists: bool,
    current_path_matches: bool,
    force: bool,
) -> bool {
    requested_new_path && path_exists && !current_path_matches && !force
}

fn uses_code_font(mode: EditorMode) -> bool {
    mode != EditorMode::Document
}

const fn profile_kind(mode: EditorMode) -> ProfileKind {
    match mode {
        EditorMode::Document => ProfileKind::Document,
        EditorMode::Code => ProfileKind::Code,
        EditorMode::Config => ProfileKind::Config,
        EditorMode::Dsl => ProfileKind::Dsl,
    }
}

fn apply_profile(document: &mut Document, profile: EditorProfile) {
    document.indent = profile.indent;
    document.auto_indent = profile.auto_indent;
    document.wrap_mode = profile.wrap_mode;
}

fn hard_wrap_for_mode(source: &str, width: usize, mode: EditorMode) -> String {
    if mode == EditorMode::Document {
        hard_wrap_markdown(source, width)
    } else {
        hard_wrap_characters(source, width)
    }
}

fn cursor_after_wrap(source: &str, cursor: usize, wrapped: &str, mode: EditorMode) -> usize {
    if mode == EditorMode::Document {
        cursor_after_hard_wrap(source, cursor, wrapped)
    } else {
        cursor_after_character_wrap(source, cursor, wrapped)
    }
}

fn quit_tab_plan(dirty: &[bool]) -> (Vec<usize>, Vec<usize>) {
    let mut clean = Vec::new();
    let mut modified = Vec::new();
    for (index, dirty) in dirty.iter().enumerate() {
        if *dirty {
            modified.push(index);
        } else {
            clean.push(index);
        }
    }
    (clean, modified)
}

fn closing_last_tab_closes_editor(remaining_tabs: usize) -> bool {
    remaining_tabs == 0
}

pub fn run() -> glib::ExitCode {
    let application = gtk::Application::builder()
        .application_id(APP_ID)
        .flags(gio::ApplicationFlags::HANDLES_OPEN | gio::ApplicationFlags::NON_UNIQUE)
        .build();
    application.connect_activate(|application| {
        let editor = Editor::new(application);
        editor.add_tab(Document::default());
        editor.window.present();
    });
    application.connect_open(|application, files, _| {
        let editor = Editor::new(application);
        for file in files {
            if let Some(path) = file.path() {
                editor.open_path(path);
            }
        }
        if editor.tabs.borrow().is_empty() {
            editor.add_tab(Document::default());
        }
        editor.window.present();
    });
    application.run()
}

struct UnsavedAlert {
    window: gtk::Window,
    back: gtk::Button,
    discard: gtk::Button,
    save: gtk::Button,
}

struct EditorTab {
    root: gtk::Overlay,
    scroller: gtk::ScrolledWindow,
    view: gtk::TextView,
    line_numbers: gtk::DrawingArea,
    buffer: gtk::TextBuffer,
    format_toast: gtk::Revealer,
    format_toast_label: gtk::Label,
    format_toast_serial: Rc<Cell<u64>>,
    detected_format: Cell<Option<&'static str>>,
    profiles: Rc<Cell<EditorSettings>>,
    profile_mode: Cell<EditorMode>,
    profile_changed: Cell<bool>,
    document: RefCell<Document>,
    vim: RefCell<VimState>,
    label: gtk::Label,
    overflow_label: gtk::Label,
    overflow_button: gtk::Button,
    tab_button: gtk::Button,
    tab_status_dot: gtk::Box,
    tab_header: gtk::Box,
    emacs_prefix: Cell<bool>,
    rendering: Cell<bool>,
    rendered_tables: RefCell<Vec<RenderedTable>>,
    rendered_bullets: RefCell<Vec<RenderedBullet>>,
    yank_register: RefCell<Option<(String, bool)>>,
    render_pending: Cell<bool>,
    scroll_pending: Cell<bool>,
}

struct RenderedTable {
    source_start: usize,
    widget: gtk::Widget,
}

struct RenderedBullet {
    source_start: usize,
    widget: gtk::Widget,
}

impl EditorTab {
    fn new(document: Document, profiles: Rc<Cell<EditorSettings>>) -> Rc<Self> {
        let effective_mode = document.effective_mode();
        let show_line_numbers = profiles.get().show_line_numbers;
        let table = gtk::TextTagTable::new();
        install_tags(&table);
        let buffer = gtk::TextBuffer::builder()
            .tag_table(&table)
            .enable_undo(true)
            .text(document.text())
            .build();
        let view = gtk::TextView::builder()
            .buffer(&buffer)
            .monospace(false)
            .wrap_mode(gtk::WrapMode::WordChar)
            .left_margin(DOCUMENT_SIDE_MARGIN_PX)
            .right_margin(DOCUMENT_SIDE_MARGIN_PX)
            .top_margin(32)
            .bottom_margin(CARET_BOTTOM_SPACE_PX)
            .pixels_above_lines(3)
            .pixels_below_lines(3)
            .accepts_tab(false)
            .build();
        view.add_css_class("editor-document");
        let line_numbers = gtk::DrawingArea::builder()
            .width_request(LINE_NUMBER_GUTTER_WIDTH_PX)
            .hexpand(false)
            .can_target(false)
            .build();
        line_numbers.add_css_class("editor-line-numbers");
        view.set_gutter(gtk::TextWindowType::Left, Some(&line_numbers));
        let scroller = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Automatic)
            .vscrollbar_policy(gtk::PolicyType::Automatic)
            .child(&view)
            .build();
        let root = gtk::Overlay::new();
        root.set_child(Some(&scroller));
        let format_toast_label = gtk::Label::new(None);
        format_toast_label.add_css_class("editor-format-toast-label");
        let format_toast_body = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        format_toast_body.add_css_class("editor-format-toast");
        format_toast_body.append(&format_toast_label);
        let format_toast = gtk::Revealer::builder()
            .transition_type(gtk::RevealerTransitionType::Crossfade)
            .transition_duration(160)
            .halign(gtk::Align::Center)
            .valign(gtk::Align::Start)
            .margin_top(12)
            .can_target(false)
            .child(&format_toast_body)
            .build();
        root.add_overlay(&format_toast);
        let label = gtk::Label::new(Some(&document.title()));
        label.set_ellipsize(pango::EllipsizeMode::Middle);
        label.set_max_width_chars(15);
        label.set_tooltip_text(Some(&document.title()));
        let overflow_label = gtk::Label::new(Some(&document.title()));
        overflow_label.set_ellipsize(pango::EllipsizeMode::Middle);
        overflow_label.set_max_width_chars(32);
        overflow_label.set_xalign(0.0);
        let overflow_button = gtk::Button::new();
        overflow_button.set_has_frame(false);
        overflow_button.set_child(Some(&overflow_label));
        overflow_button.add_css_class("editor-menu-action");
        let tab_status_dot = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        tab_status_dot.add_css_class("editor-tab-status-dot");
        tab_status_dot.set_size_request(7, 7);
        tab_status_dot.set_halign(gtk::Align::Center);
        tab_status_dot.set_valign(gtk::Align::Center);
        tab_status_dot.set_hexpand(false);
        tab_status_dot.set_vexpand(false);
        tab_status_dot.set_visible(false);
        let tab_button_content = gtk::Box::new(gtk::Orientation::Horizontal, 7);
        tab_button_content.append(&tab_status_dot);
        tab_button_content.append(&label);
        let tab_button = gtk::Button::new();
        tab_button.set_has_frame(false);
        tab_button.set_child(Some(&tab_button_content));
        tab_button.add_css_class("editor-header-tab");
        let tab_header = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        tab_header.add_css_class("editor-title-tab");
        tab_header.add_css_class("editor-header-tab-group");
        tab_header.append(&tab_button);
        let tab = Rc::new(Self {
            root,
            scroller,
            view,
            line_numbers,
            buffer,
            format_toast,
            format_toast_label,
            format_toast_serial: Rc::new(Cell::new(0)),
            detected_format: Cell::new(None),
            profiles,
            profile_mode: Cell::new(effective_mode),
            profile_changed: Cell::new(false),
            document: RefCell::new(document),
            vim: RefCell::new(VimState::default()),
            label,
            overflow_label,
            overflow_button,
            tab_button,
            tab_status_dot,
            tab_header,
            emacs_prefix: Cell::new(false),
            rendering: Cell::new(false),
            rendered_tables: RefCell::new(Vec::new()),
            rendered_bullets: RefCell::new(Vec::new()),
            yank_register: RefCell::new(None),
            render_pending: Cell::new(false),
            scroll_pending: Cell::new(false),
        });
        {
            let weak_tab = Rc::downgrade(&tab);
            tab.root.connect_get_child_position(move |_, child| {
                weak_tab.upgrade()?.overlay_position(child)
            });
        }
        for adjustment in [tab.scroller.hadjustment(), tab.scroller.vadjustment()] {
            let tab = Rc::downgrade(&tab);
            adjustment.connect_value_changed(move |_| {
                if let Some(tab) = tab.upgrade() {
                    tab.root.queue_allocate();
                }
            });
        }
        {
            let weak_tab = Rc::downgrade(&tab);
            tab.view.connect_notify_local(Some("width"), move |_, _| {
                if let Some(tab) = weak_tab.upgrade() {
                    tab.apply_wrap_geometry();
                }
            });
        }
        tab.connect_model();
        {
            let weak_tab = Rc::downgrade(&tab);
            tab.line_numbers.set_draw_func(move |area, context, _, _| {
                let Some(tab) = weak_tab.upgrade() else {
                    return;
                };
                draw_line_numbers(&tab.view, &tab.buffer, area, context);
            });
        }
        {
            let gutter = tab.line_numbers.clone();
            tab.scroller.vadjustment().connect_value_changed(move |_| {
                gutter.queue_draw();
            });
        }
        tab.set_line_numbers_visible(show_line_numbers);
        tab.render();
        tab
    }

    fn connect_model(self: &Rc<Self>) {
        let tab = Rc::clone(self);
        self.buffer.connect_changed(move |buffer| {
            if tab.rendering.get() {
                return;
            }
            let mut text = buffer
                .text(&buffer.start_iter(), &buffer.end_iter(), true)
                .to_string();
            let normalized = normalize_ordered_lists(&text);
            if normalized != text {
                let cursor = buffer.cursor_position().max(0) as usize;
                let normalized_cursor =
                    normalize_ordered_lists(&text.chars().take(cursor).collect::<String>())
                        .chars()
                        .count();
                tab.rendering.set(true);
                buffer.set_text(&normalized);
                let restored = buffer.iter_at_offset(
                    normalized_cursor
                        .min(normalized.chars().count())
                        .min(i32::MAX as usize) as i32,
                );
                buffer.place_cursor(&restored);
                tab.rendering.set(false);
                text = normalized;
            }
            tab.document.borrow_mut().set_text(text.clone());
            let effective_mode = tab.document.borrow().effective_mode();
            if tab.profile_mode.replace(effective_mode) != effective_mode {
                let profile = tab.profiles.get().profile(profile_kind(effective_mode));
                apply_profile(&mut tab.document.borrow_mut(), profile);
                tab.profile_changed.set(true);
                tab.apply_wrap_geometry();
            }
            let hard_width = tab.document.borrow().wrap_mode.columns();
            if let Some(width) = hard_width {
                let wrapped = hard_wrap_for_mode(&text, width, effective_mode);
                if wrapped != text {
                    let cursor = buffer.cursor_position().max(0) as usize;
                    let restored = cursor_after_wrap(&text, cursor, &wrapped, effective_mode);
                    tab.rendering.set(true);
                    buffer.set_text(&wrapped);
                    buffer.place_cursor(
                        &buffer.iter_at_offset(restored.min(i32::MAX as usize) as i32),
                    );
                    tab.rendering.set(false);
                    text = wrapped;
                }
            }
            tab.document.borrow_mut().set_text(text);
            tab.update_title();
            tab.render();
        });
        let tab = Rc::clone(self);
        self.buffer.connect_cursor_position_notify(move |_| {
            let cursor = tab.buffer.cursor_position().max(0) as usize;
            tab.document.borrow_mut().cursor = cursor;
            tab.queue_render();
            tab.keep_cursor_visible();
        });
    }

    fn queue_render(self: &Rc<Self>) {
        if self.render_pending.replace(true) {
            return;
        }
        let tab = Rc::downgrade(self);
        glib::idle_add_local_once(move || {
            let Some(tab) = tab.upgrade() else {
                return;
            };
            tab.render_pending.set(false);
            tab.render();
        });
    }

    fn keep_cursor_visible(self: &Rc<Self>) {
        if self.scroll_pending.replace(true) {
            return;
        }
        let tab = Rc::downgrade(self);
        glib::idle_add_local_once(move || {
            let Some(tab) = tab.upgrade() else {
                return;
            };
            tab.scroll_pending.set(false);
            let margin = caret_scroll_margin(tab.view.visible_rect().height());
            tab.view
                .scroll_to_mark(&tab.buffer.get_insert(), margin, false, 0.0, 0.0);
        });
    }

    fn render(&self) {
        if self.rendering.replace(true) {
            return;
        }
        let start = self.buffer.start_iter();
        let end = self.buffer.end_iter();
        self.buffer.remove_all_tags(&start, &end);
        self.clear_rendered_tables();
        self.clear_rendered_bullets();
        let document = self.document.borrow();
        let source = document.text();
        let effective_mode = document.effective_mode();
        self.apply_wrap_geometry_for(document.wrap_mode, effective_mode);
        self.update_format_toast(
            document.mode,
            detected_format_name(document.path(), source, effective_mode),
            !source.trim().is_empty(),
        );
        if uses_code_font(effective_mode) {
            apply_named(&self.buffer, "code-document", 0, source.chars().count());
        }
        if !document.live_rendering || !self.vim.borrow().mode.presents_markdown() {
            self.rendering.set(false);
            return;
        }
        if effective_mode != EditorMode::Document {
            let language = document
                .path()
                .and_then(language_from_path)
                .or_else(|| detect_language(source))
                .unwrap_or(CodeLanguage::Generic);
            for syntax in highlight_syntax(source, language, 0) {
                apply_named(
                    &self.buffer,
                    syntax_tag_name(syntax.kind),
                    syntax.range.start,
                    syntax.range.end,
                );
            }
        } else {
            let spans = parse(document.text());
            let chars: Vec<char> = source.chars().collect();
            let presentation_cursor = presentation_cursor(document.cursor);
            let presented = presentation_spans(source, &spans, presentation_cursor);
            for span in &presented {
                apply_span(&self.buffer, span, &chars, document.indent.width);
                if span.kind == SpanKind::UnorderedList {
                    self.render_bullet_marker(span);
                }
            }
            for range in hidden_markers(source, &spans, presentation_cursor) {
                apply_named(&self.buffer, "hidden", range.start, range.end);
            }
            let active_code_block = active_code_block_range(&spans, presentation_cursor);
            for region in fenced_regions(source) {
                let editing_region = active_code_block.as_ref().is_some_and(|block| {
                    region.range.start >= block.start && region.range.end <= block.end
                });
                if !editing_region {
                    apply_named(
                        &self.buffer,
                        "code-block",
                        region.range.start,
                        region.range.end,
                    );
                }
                let code: String = chars[region.range.clone()].iter().collect();
                for syntax in highlight_syntax(&code, region.language, region.range.start) {
                    apply_named(
                        &self.buffer,
                        syntax_tag_name(syntax.kind),
                        syntax.range.start,
                        syntax.range.end,
                    );
                }
            }
            let table_layouts = table_layouts(source, &spans);
            self.render_table_grids(source, &spans, &table_layouts, presentation_cursor);
        }
        self.rendering.set(false);
    }

    fn apply_wrap_geometry(&self) {
        let document = self.document.borrow();
        self.apply_wrap_geometry_for(document.wrap_mode, document.effective_mode());
    }

    fn apply_wrap_geometry_for(&self, _wrap_mode: WrapMode, mode: EditorMode) {
        // Documents wrap at word boundaries. Programming and configuration
        // modes wrap at any character so long tokens never leave the viewport.
        self.view.set_wrap_mode(if mode == EditorMode::Document {
            gtk::WrapMode::Word
        } else {
            gtk::WrapMode::Char
        });
        self.view.set_right_margin(DOCUMENT_SIDE_MARGIN_PX);
    }

    fn update_format_toast(
        &self,
        selection: ModeSelection,
        format: &'static str,
        has_content: bool,
    ) {
        if selection != ModeSelection::Automatic || !has_content {
            self.detected_format.set(None);
            self.format_toast_serial
                .set(self.format_toast_serial.get().wrapping_add(1));
            self.format_toast.set_reveal_child(false);
            return;
        }
        if self.detected_format.replace(Some(format)) == Some(format) {
            return;
        }

        self.format_toast_label
            .set_label(&format!("{format} format detected"));
        self.format_toast.set_reveal_child(true);
        let serial = self.format_toast_serial.get().wrapping_add(1);
        self.format_toast_serial.set(serial);
        let current_serial = Rc::clone(&self.format_toast_serial);
        let revealer = self.format_toast.clone();
        glib::timeout_add_local_once(Duration::from_millis(2600), move || {
            if current_serial.get() == serial {
                revealer.set_reveal_child(false);
            }
        });
    }

    fn clear_rendered_tables(&self) {
        for table in self.rendered_tables.borrow_mut().drain(..) {
            self.root.remove_overlay(&table.widget);
        }
    }

    fn clear_rendered_bullets(&self) {
        for bullet in self.rendered_bullets.borrow_mut().drain(..) {
            self.root.remove_overlay(&bullet.widget);
        }
    }

    fn render_bullet_marker(&self, span: &MarkdownSpan) {
        let Some(marker) = span.list_marker() else {
            return;
        };
        let bullet = gtk::DrawingArea::builder()
            .width_request(8)
            .height_request(8)
            .can_target(false)
            .build();
        bullet.set_draw_func(|_, context, width, height| {
            context.set_source_rgb(0.97, 0.69, 0.28);
            context.arc(
                f64::from(width) / 2.0,
                f64::from(height) / 2.0,
                f64::from(width.min(height)) / 2.0,
                0.0,
                std::f64::consts::TAU,
            );
            let _ = context.fill();
        });
        let widget = bullet.upcast::<gtk::Widget>();
        self.root.add_overlay(&widget);
        self.root.set_clip_overlay(&widget, true);
        self.rendered_bullets.borrow_mut().push(RenderedBullet {
            source_start: marker.start,
            widget,
        });
        self.root.queue_allocate();
    }

    fn render_table_grids(
        &self,
        source: &str,
        spans: &[MarkdownSpan],
        layouts: &[outpost_editor::markdown::TableRowLayout],
        cursor: usize,
    ) {
        let chars = source.chars().collect::<Vec<_>>();
        let mut block = Vec::new();

        for layout in layouts {
            let kind = spans
                .iter()
                .find(|span| span.full == layout.full)
                .map(|span| span.kind);
            if kind == Some(SpanKind::TableHeader) && !block.is_empty() {
                self.add_table_grid(&chars, &block, cursor);
                block.clear();
            }
            block.push(layout);
        }
        if !block.is_empty() {
            self.add_table_grid(&chars, &block, cursor);
        }
    }

    fn add_table_grid(
        &self,
        chars: &[char],
        rows: &[&outpost_editor::markdown::TableRowLayout],
        cursor: usize,
    ) {
        let Some(first) = rows.first() else {
            return;
        };
        let table_end = rows.last().map_or(first.full.end, |row| row.full.end);
        let editing_end = table_editing_end(chars, table_end);
        if cursor >= first.full.start && cursor <= editing_end {
            let start = self.buffer.iter_at_offset(first.full.start as i32);
            let end = self.buffer.iter_at_offset(table_end as i32);
            self.buffer.remove_all_tags(&start, &end);
            return;
        }

        let grid = gtk::Grid::new();
        grid.add_css_class("markdown-table");
        grid.set_row_homogeneous(false);
        grid.set_column_homogeneous(false);
        grid.set_can_target(true);

        for (row_index, row) in rows.iter().enumerate() {
            for (column_index, cell) in row.cells.iter().enumerate() {
                let text = chars[cell.content.clone()].iter().collect::<String>();
                let label = gtk::Label::new(Some(&text));
                label.add_css_class("markdown-table-cell");
                if row_index == 0 {
                    label.add_css_class("markdown-table-header-cell");
                }
                label.set_xalign(0.0);
                label.set_hexpand(true);
                label.set_can_target(false);
                grid.attach(&label, column_index as i32, row_index as i32, 1, 1);
            }
        }

        let click = gtk::GestureClick::new();
        let buffer = self.buffer.clone();
        let view = self.view.clone();
        let source_start = first.full.start;
        click.connect_pressed(move |_, _, _, _| {
            view.grab_focus();
            let iter = buffer.iter_at_offset(source_start.min(i32::MAX as usize) as i32);
            buffer.place_cursor(&iter);
        });
        grid.add_controller(click);

        let scroll = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::BOTH_AXES);
        let horizontal_adjustment = self.scroller.hadjustment();
        let vertical_adjustment = self.scroller.vadjustment();
        scroll.connect_scroll(move |controller, dx, dy| {
            let unit = controller.unit();
            forward_scroll(&horizontal_adjustment, dx, unit);
            forward_scroll(&vertical_adjustment, dy, unit);
            glib::Propagation::Stop
        });
        grid.add_controller(scroll);

        let widget = grid.upcast::<gtk::Widget>();
        self.root.add_overlay(&widget);
        self.root.set_clip_overlay(&widget, true);
        self.rendered_tables.borrow_mut().push(RenderedTable {
            source_start: first.full.start,
            widget,
        });
        apply_named(
            &self.buffer,
            "table-source-hidden",
            first.full.start,
            table_end,
        );
        self.root.queue_allocate();
    }

    fn overlay_position(&self, child: &gtk::Widget) -> Option<gdk::Rectangle> {
        if let Some(bullet) = self
            .rendered_bullets
            .borrow()
            .iter()
            .find(|bullet| bullet.widget == *child)
        {
            let iter = self
                .buffer
                .iter_at_offset(bullet.source_start.min(i32::MAX as usize) as i32);
            let location = self.view.iter_location(&iter);
            let (x, y) = self.view.buffer_to_window_coords(
                gtk::TextWindowType::Widget,
                location.x(),
                location.y(),
            );
            let (_, natural) = child.preferred_size();
            return Some(gdk::Rectangle::new(
                x + (location.width() - natural.width()) / 2,
                y + (location.height() - natural.height()) / 2,
                natural.width(),
                natural.height(),
            ));
        }

        let rendered_tables = self.rendered_tables.borrow();
        let table = rendered_tables
            .iter()
            .find(|table| table.widget == *child)?;
        let iter = self
            .buffer
            .iter_at_offset(table.source_start.min(i32::MAX as usize) as i32);
        let location = self.view.iter_location(&iter);
        let (x, y) = self.view.buffer_to_window_coords(
            gtk::TextWindowType::Widget,
            location.x(),
            location.y(),
        );
        let (_, natural) = child.preferred_size();
        Some(gdk::Rectangle::new(x, y, natural.width(), natural.height()))
    }

    fn set_live_rendering(&self, enabled: bool) {
        self.document.borrow_mut().live_rendering = enabled;
        self.render();
    }

    fn set_line_numbers_visible(&self, visible: bool) {
        self.line_numbers.set_visible(visible);
        self.line_numbers.queue_draw();
    }

    fn update_title(&self) {
        let title = self.document.borrow().title();
        self.label.set_label(&title);
        self.label.set_tooltip_text(Some(&title));
        self.overflow_label.set_label(&title);
    }

    fn sync_document_from_buffer(&self) {
        let text = self
            .buffer
            .text(&self.buffer.start_iter(), &self.buffer.end_iter(), true)
            .to_string();
        self.document.borrow_mut().set_text(text);
    }
}

struct Editor {
    window: gtk::ApplicationWindow,
    working_directory: PathBuf,
    notebook: gtk::Notebook,
    header_tabs: gtk::Box,
    header_scroll: gtk::ScrolledWindow,
    tab_overflow_button: gtk::MenuButton,
    tab_overflow_list: gtk::Box,
    tabs: RefCell<Vec<Rc<EditorTab>>>,
    live_toggle: gtk::Switch,
    line_numbers_toggle: gtk::Switch,
    wrap_mode: gtk::DropDown,
    auto_indent_toggle: gtk::Switch,
    indent_style: gtk::DropDown,
    indent_width: gtk::SpinButton,
    automatic_mode: gtk::CheckButton,
    document_mode: gtk::CheckButton,
    code_mode: gtk::CheckButton,
    config_mode: gtk::CheckButton,
    dsl_mode: gtk::CheckButton,
    mode_summary: gtk::Label,
    mode_label: gtk::Label,
    status: gtk::Label,
    mode_bar: gtk::Box,
    insert_button: gtk::Button,
    command_save_button: gtk::Button,
    command_open_button: gtk::Button,
    command_help_button: gtk::Button,
    command_quit_button: gtk::Button,
    search_bar: gtk::SearchBar,
    search_entry: gtk::SearchEntry,
    command_entry: gtk::Entry,
    command_completion_popover: gtk::Popover,
    command_completion_list: gtk::Box,
    profiles: Rc<Cell<EditorSettings>>,
    emacs_joke_index: Cell<usize>,
    force_close: Cell<bool>,
    unsaved_dialog_open: Cell<bool>,
}

impl Editor {
    fn new(application: &gtk::Application) -> Rc<Self> {
        install_css();
        let home = glib::home_dir();
        let current_directory = std::env::current_dir().ok();
        let working_directory = starting_directory(current_directory.as_deref(), &home);
        let window = gtk::ApplicationWindow::builder()
            .application(application)
            .title("Outpost Editor")
            .default_width(1024)
            .default_height(720)
            .build();
        let notebook = gtk::Notebook::builder()
            .scrollable(true)
            .enable_popup(true)
            .show_tabs(false)
            .build();
        notebook.add_css_class("editor-tabs");
        let header_tabs = gtk::Box::new(gtk::Orientation::Horizontal, 2);
        header_tabs.add_css_class("editor-header-tabs");
        header_tabs.set_visible(true);
        let header_scroll = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vscrollbar_policy(gtk::PolicyType::Never)
            .min_content_width(0)
            .propagate_natural_width(false)
            .hexpand(true)
            .child(&header_tabs)
            .build();
        header_scroll.add_css_class("editor-tab-viewport");
        let tab_overflow_list = gtk::Box::new(gtk::Orientation::Vertical, 2);
        tab_overflow_list.add_css_class("editor-tab-overflow-list");
        let tab_overflow_popover = gtk::Popover::new();
        tab_overflow_popover.set_has_arrow(false);
        tab_overflow_popover.add_css_class("editor-menu-popover");
        tab_overflow_popover.set_child(Some(&tab_overflow_list));
        let tab_overflow_button = gtk::MenuButton::builder()
            .icon_name("pan-down-symbolic")
            .tooltip_text("Show all tabs")
            .popover(&tab_overflow_popover)
            .build();
        tab_overflow_button.add_css_class("flat");
        tab_overflow_button.add_css_class("editor-tab-overflow");
        tab_overflow_button.set_visible(false);

        let live_toggle = gtk::Switch::new();
        live_toggle.set_active(true);
        live_toggle.set_tooltip_text(Some(
            "Render completed Markdown after the caret leaves its source",
        ));
        let saved_settings = EditorSettings::load();
        let line_numbers_toggle = gtk::Switch::new();
        line_numbers_toggle.set_active(saved_settings.show_line_numbers);
        line_numbers_toggle.set_tooltip_text(Some("Show line numbers beside the document"));
        let profiles = Rc::new(Cell::new(saved_settings));
        let defaults = saved_settings.document;
        let wrap_mode = gtk::DropDown::from_strings(&[
            "Soft — Window",
            "Hard — 80 columns",
            "Hard — 100 columns",
            "Hard — 120 columns",
        ]);
        wrap_mode.set_selected(defaults.wrap_mode.selected());
        wrap_mode.set_tooltip_text(Some(
            "Soft wraps visually; Hard inserts line breaks into ordinary prose",
        ));
        wrap_mode.add_css_class("editor-shelf-choice");
        let auto_indent_toggle = gtk::Switch::new();
        auto_indent_toggle.set_active(defaults.auto_indent);
        auto_indent_toggle.set_tooltip_text(Some("Continue indentation and list markers on Enter"));
        let indent_style = gtk::DropDown::from_strings(&["Spaces", "Tabs"]);
        indent_style.set_selected(u32::from(defaults.indent.style == IndentStyle::Tabs));
        indent_style.set_tooltip_text(Some("Choose spaces or tab characters for indentation"));
        indent_style.add_css_class("editor-shelf-choice");
        let adjustment =
            gtk::Adjustment::new(f64::from(defaults.indent.width), 1.0, 8.0, 1.0, 1.0, 0.0);
        let indent_width = gtk::SpinButton::new(Some(&adjustment), 1.0, 0);
        indent_width.set_tooltip_text(Some("Indent size and visual tab stop"));
        indent_width.add_css_class("editor-shelf-stepper");
        let automatic_mode = gtk::CheckButton::with_label("Automatic");
        automatic_mode.set_active(true);
        automatic_mode.set_tooltip_text(Some("Infer the mode from the filename, then content"));
        let document_mode = gtk::CheckButton::with_label("Document");
        document_mode.set_group(Some(&automatic_mode));
        let code_mode = gtk::CheckButton::with_label("Code");
        code_mode.set_group(Some(&automatic_mode));
        let config_mode = gtk::CheckButton::with_label("Config");
        config_mode.set_group(Some(&automatic_mode));
        let dsl_mode = gtk::CheckButton::with_label("DSL");
        dsl_mode.set_group(Some(&automatic_mode));
        let mode_summary = gtk::Label::new(Some("Markdown"));
        mode_summary.set_hexpand(true);
        mode_summary.set_xalign(1.0);
        mode_summary.add_css_class("dim-label");
        let mode_label = gtk::Label::new(Some(":"));
        mode_label.add_css_class("editor-mode");
        let status = gtk::Label::new(Some("Markdown • Spaces: 4"));
        status.set_hexpand(true);
        status.set_xalign(0.0);
        status.add_css_class("editor-status");
        let mode_bar = gtk::Box::new(gtk::Orientation::Horizontal, 4);
        mode_bar.add_css_class("editor-footer");
        mode_bar.set_visible(false);
        let insert_button = gtk::Button::with_label("Insert");
        insert_button.set_tooltip_text(Some("Return to ordinary text editing"));
        insert_button.add_css_class("flat");
        insert_button.add_css_class("editor-command-action");
        let command_save_button = gtk::Button::with_label("Save");
        command_save_button.set_tooltip_text(Some("Save this document"));
        command_save_button.add_css_class("flat");
        command_save_button.add_css_class("editor-command-action");
        let command_open_button = gtk::Button::with_label("Open");
        command_open_button.set_tooltip_text(Some("Open a document"));
        command_open_button.add_css_class("flat");
        command_open_button.add_css_class("editor-command-action");
        let command_help_button = gtk::Button::with_label("Help");
        command_help_button.set_tooltip_text(Some("Show supported editor commands"));
        command_help_button.add_css_class("flat");
        command_help_button.add_css_class("editor-command-action");
        let command_quit_button = gtk::Button::with_label("Quit");
        command_quit_button.set_tooltip_text(Some("Close this document"));
        command_quit_button.add_css_class("flat");
        command_quit_button.add_css_class("editor-command-action");
        let search_bar = gtk::SearchBar::new();
        let search_entry = gtk::SearchEntry::builder()
            .placeholder_text("Find in document")
            .hexpand(true)
            .build();
        search_bar.set_child(Some(&search_entry));
        search_bar.connect_entry(&search_entry);
        let command_entry = gtk::Entry::builder()
            .hexpand(true)
            .has_frame(false)
            .placeholder_text("o <file>, w, wq, q, or help")
            .build();
        command_entry.add_css_class("editor-command-entry");
        command_entry.set_visible(false);
        let command_completion_list = gtk::Box::new(gtk::Orientation::Vertical, 2);
        command_completion_list.add_css_class("editor-command-completion");
        let command_completion_popover = gtk::Popover::new();
        command_completion_popover.set_has_arrow(false);
        command_completion_popover.set_autohide(false);
        command_completion_popover.set_focusable(false);
        command_completion_popover.set_position(gtk::PositionType::Top);
        command_completion_popover.set_halign(gtk::Align::Start);
        command_completion_popover.set_pointing_to(Some(&gdk::Rectangle::new(0, 0, 1, 1)));
        command_completion_popover.add_css_class("editor-command-completion-popover");
        command_completion_popover.set_child(Some(&command_completion_list));
        command_completion_popover.set_parent(&command_entry);

        let editor = Rc::new(Self {
            window,
            working_directory,
            notebook,
            header_tabs,
            header_scroll,
            tab_overflow_button,
            tab_overflow_list,
            tabs: RefCell::new(Vec::new()),
            live_toggle,
            line_numbers_toggle,
            wrap_mode,
            auto_indent_toggle,
            indent_style,
            indent_width,
            automatic_mode,
            document_mode,
            code_mode,
            config_mode,
            dsl_mode,
            mode_summary,
            mode_label,
            status,
            mode_bar,
            insert_button,
            command_save_button,
            command_open_button,
            command_help_button,
            command_quit_button,
            search_bar,
            search_entry,
            command_entry,
            command_completion_popover,
            command_completion_list,
            profiles,
            emacs_joke_index: Cell::new(0),
            force_close: Cell::new(false),
            unsaved_dialog_open: Cell::new(false),
        });
        editor.build_chrome();
        editor.connect_controls();
        editor
    }

    fn build_chrome(self: &Rc<Self>) {
        let menu_button = gtk::ToggleButton::new();
        let menu_button_content = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        let menu_button_label = gtk::Label::new(Some("Editor"));
        let menu_button_arrow = gtk::Image::from_icon_name("pan-down-symbolic");
        menu_button_content.append(&menu_button_label);
        menu_button_content.append(&menu_button_arrow);
        menu_button.set_child(Some(&menu_button_content));
        menu_button.set_tooltip_text(Some("Show document and editor commands"));
        menu_button.add_css_class("flat");
        menu_button.add_css_class("editor-title-tab");
        menu_button.add_css_class("editor-menu-button");

        let new_tab_button = gtk::Button::with_label("+");
        new_tab_button.set_tooltip_text(Some("New tab (Ctrl+N)"));
        new_tab_button.add_css_class("flat");
        new_tab_button.add_css_class("editor-new-tab");

        let menu_shelf = gtk::Box::new(gtk::Orientation::Vertical, 0);
        menu_shelf.add_css_class("editor-command-shelf");
        let shelf_groups = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        shelf_groups.add_css_class("editor-command-shelf-groups");

        let document_group = menu_group("Document");
        let rendering_group = menu_group("Rendering");
        let editing_group = menu_group("Editing");

        let mode_row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        let mode_label = gtk::Label::new(Some("Mode"));
        mode_label.set_xalign(0.0);
        self.mode_summary.set_hexpand(true);
        mode_row.append(&mode_label);
        mode_row.append(&self.mode_summary);
        mode_row.append(&gtk::Image::from_icon_name("go-next-symbolic"));
        let mode_menu_button = gtk::MenuButton::new();
        mode_menu_button.set_has_frame(false);
        mode_menu_button.set_child(Some(&mode_row));
        mode_menu_button.add_css_class("editor-menu-action");
        mode_menu_button.add_css_class("editor-mode-choice");
        mode_menu_button.set_tooltip_text(Some("Choose how this tab is rendered"));

        let mode_menu = gtk::Box::new(gtk::Orientation::Vertical, 4);
        mode_menu.add_css_class("editor-menu");
        mode_menu.set_margin_top(10);
        mode_menu.set_margin_bottom(10);
        mode_menu.set_margin_start(10);
        mode_menu.set_margin_end(10);
        let mode_heading = gtk::Label::new(Some("Rendering mode"));
        mode_heading.set_xalign(0.0);
        mode_heading.add_css_class("editor-menu-section");
        mode_menu.append(&mode_heading);
        self.document_mode.set_label(Some("Document (Markdown)"));
        mode_menu.append(&self.automatic_mode);
        mode_menu.append(&self.document_mode);
        mode_menu.append(&self.code_mode);
        mode_menu.append(&self.config_mode);
        mode_menu.append(&self.dsl_mode);
        let mode_popover = gtk::Popover::new();
        mode_popover.set_has_arrow(false);
        mode_popover.set_position(gtk::PositionType::Right);
        mode_popover.add_css_class("editor-menu-popover");
        mode_popover.set_child(Some(&mode_menu));
        mode_menu_button.set_popover(Some(&mode_popover));
        let new_button = menu_action("New tab", "Ctrl+N");
        let open_button = menu_action("Open…", "Ctrl+O");
        let save_button = menu_action("Save", "Ctrl+S");
        let save_as_button = menu_action("Save as…", "Ctrl+Shift+S");
        let search_button = menu_action("Find", "Ctrl+F");
        document_group.append(&new_button);
        document_group.append(&open_button);
        document_group.append(&save_button);
        document_group.append(&save_as_button);
        document_group.append(&search_button);

        rendering_group.append(&mode_menu_button);
        rendering_group.append(&setting_switch_row("Live rendering", &self.live_toggle));
        rendering_group.append(&setting_switch_row(
            "Line numbers",
            &self.line_numbers_toggle,
        ));
        let wrap_mode_row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        wrap_mode_row.add_css_class("editor-setting-row");
        let wrap_mode_label = gtk::Label::new(Some("Wrapping"));
        wrap_mode_label.set_hexpand(true);
        wrap_mode_label.set_xalign(0.0);
        wrap_mode_row.append(&wrap_mode_label);
        wrap_mode_row.append(&self.wrap_mode);
        rendering_group.append(&wrap_mode_row);

        editing_group.append(&setting_switch_row("Auto-indent", &self.auto_indent_toggle));

        let style_row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        style_row.add_css_class("editor-setting-row");
        let style_label = gtk::Label::new(Some("Indent with"));
        style_label.set_hexpand(true);
        style_label.set_xalign(0.0);
        style_row.append(&style_label);
        style_row.append(&self.indent_style);
        editing_group.append(&style_row);

        let width_row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        width_row.add_css_class("editor-setting-row");
        let width_label = gtk::Label::new(Some("Indent size"));
        width_label.set_hexpand(true);
        width_label.set_xalign(0.0);
        width_row.append(&width_label);
        width_row.append(&self.indent_width);
        editing_group.append(&width_row);

        shelf_groups.append(&document_group);
        shelf_groups.append(&shelf_separator());
        shelf_groups.append(&rendering_group);
        shelf_groups.append(&shelf_separator());
        shelf_groups.append(&editing_group);
        menu_shelf.append(&shelf_groups);

        let directory_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        directory_row.add_css_class("editor-working-directory");
        let directory_icon = gtk::Image::from_icon_name("folder-symbolic");
        directory_icon.add_css_class("editor-working-directory-icon");
        directory_row.append(&directory_icon);
        let directory_heading = gtk::Label::new(Some("Working directory"));
        directory_heading.set_xalign(0.0);
        directory_heading.add_css_class("editor-working-directory-heading");
        directory_row.append(&directory_heading);
        let directory_label = gtk::Label::new(Some(&self.working_directory.display().to_string()));
        directory_label.set_xalign(0.0);
        directory_label.set_hexpand(true);
        directory_label.set_ellipsize(pango::EllipsizeMode::Middle);
        directory_label.set_tooltip_text(Some(&self.working_directory.display().to_string()));
        directory_label.add_css_class("editor-menu-path");
        directory_row.append(&directory_label);
        menu_shelf.append(&directory_row);

        let menu_revealer = gtk::Revealer::builder()
            .transition_type(gtk::RevealerTransitionType::SlideDown)
            .transition_duration(180)
            .reveal_child(false)
            .child(&menu_shelf)
            .build();
        menu_revealer.add_css_class("editor-command-shelf-revealer");
        {
            let menu_revealer = menu_revealer.clone();
            let menu_button_arrow = menu_button_arrow.clone();
            menu_button.connect_toggled(move |button| {
                menu_revealer.set_reveal_child(button.is_active());
                menu_button_arrow.set_icon_name(Some(if button.is_active() {
                    "pan-up-symbolic"
                } else {
                    "pan-down-symbolic"
                }));
            });
        }
        let window_bar = gtk::HeaderBar::new();
        window_bar.set_show_title_buttons(true);
        window_bar.set_decoration_layout(Some(":minimize,maximize,close"));
        window_bar.pack_start(&menu_button);
        let tab_strip = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        tab_strip.set_hexpand(true);
        tab_strip.add_css_class("editor-title-tab-strip");
        tab_strip.append(&new_tab_button);
        tab_strip.append(&self.header_scroll);
        tab_strip.append(&self.tab_overflow_button);
        window_bar.set_title_widget(Some(&tab_strip));
        self.window.set_titlebar(Some(&window_bar));

        self.mode_bar.append(&self.mode_label);
        self.mode_bar.append(&self.status);
        self.mode_bar.append(&self.command_entry);
        self.mode_bar.append(&self.insert_button);
        self.mode_bar.append(&self.command_save_button);
        self.mode_bar.append(&self.command_open_button);
        self.mode_bar.append(&self.command_help_button);
        self.mode_bar.append(&self.command_quit_button);

        let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
        content.append(&menu_revealer);
        content.append(&self.search_bar);
        content.append(&self.notebook);
        content.append(&self.mode_bar);
        self.notebook.set_vexpand(true);
        self.window.set_child(Some(&content));

        {
            let editor = Rc::clone(self);
            let menu_revealer = menu_revealer.clone();
            let menu_button = menu_button.clone();
            new_button.connect_clicked(move |_| {
                menu_button.set_active(false);
                menu_revealer.set_reveal_child(false);
                editor.add_tab(Document::default());
            });
        }
        {
            let editor = Rc::clone(self);
            new_tab_button.connect_clicked(move |_| {
                editor.add_tab(Document::default());
            });
        }
        {
            let editor = Rc::clone(self);
            let menu_revealer = menu_revealer.clone();
            let menu_button = menu_button.clone();
            open_button.connect_clicked(move |_| {
                menu_button.set_active(false);
                menu_revealer.set_reveal_child(false);
                editor.open_dialog();
            });
        }
        {
            let editor = Rc::clone(self);
            let menu_revealer = menu_revealer.clone();
            let menu_button = menu_button.clone();
            save_button.connect_clicked(move |_| {
                menu_button.set_active(false);
                menu_revealer.set_reveal_child(false);
                editor.save_active(false);
            });
        }
        {
            let editor = Rc::clone(self);
            let menu_revealer = menu_revealer.clone();
            let menu_button = menu_button.clone();
            save_as_button.connect_clicked(move |_| {
                menu_button.set_active(false);
                menu_revealer.set_reveal_child(false);
                editor.save_active(true);
            });
        }
        {
            let editor = Rc::clone(self);
            let menu_revealer = menu_revealer.clone();
            let menu_button = menu_button.clone();
            search_button.connect_clicked(move |_| {
                menu_button.set_active(false);
                menu_revealer.set_reveal_child(false);
                editor.search_bar.set_search_mode(true);
                editor.search_entry.grab_focus();
            });
        }
    }

    fn connect_controls(self: &Rc<Self>) {
        {
            let editor = Rc::clone(self);
            self.insert_button.connect_clicked(move |_| {
                editor.enter_insert_mode();
            });
        }
        {
            let editor = Rc::clone(self);
            self.command_save_button.connect_clicked(move |_| {
                editor.save_active(false);
            });
        }
        {
            let editor = Rc::clone(self);
            self.command_open_button.connect_clicked(move |_| {
                editor.open_dialog();
            });
        }
        {
            let editor = Rc::clone(self);
            self.command_help_button.connect_clicked(move |_| {
                editor.show_command_help();
            });
        }
        {
            let editor = Rc::clone(self);
            self.command_quit_button.connect_clicked(move |_| {
                editor.quit_active(false);
            });
        }
        {
            let editor = Rc::clone(self);
            self.live_toggle.connect_active_notify(move |button| {
                if let Some(tab) = editor.active_tab() {
                    tab.set_live_rendering(button.is_active());
                    editor.refresh_status();
                }
            });
        }
        {
            let editor = Rc::clone(self);
            self.line_numbers_toggle
                .connect_active_notify(move |button| {
                    let visible = button.is_active();
                    for tab in editor.tabs.borrow().iter() {
                        tab.set_line_numbers_visible(visible);
                    }
                    let mut settings = editor.profiles.get();
                    settings.show_line_numbers = visible;
                    editor.profiles.set(settings);
                    editor.persist_settings();
                });
        }
        {
            let editor = Rc::clone(self);
            self.auto_indent_toggle
                .connect_active_notify(move |button| {
                    if let Some(tab) = editor.active_tab() {
                        tab.document.borrow_mut().auto_indent = button.is_active();
                        editor.remember_active_profile(&tab);
                        editor.persist_settings();
                        editor.refresh_status();
                    }
                });
        }
        {
            let editor = Rc::clone(self);
            self.wrap_mode.connect_selected_notify(move |drop_down| {
                if let Some(tab) = editor.active_tab() {
                    let mode = WrapMode::from_selected(drop_down.selected());
                    tab.document.borrow_mut().wrap_mode = mode;
                    if let Some(width) = mode.columns() {
                        tab.sync_document_from_buffer();
                        let document = tab.document.borrow();
                        let source = document.text().to_owned();
                        let effective_mode = document.effective_mode();
                        drop(document);
                        let wrapped = hard_wrap_for_mode(&source, width, effective_mode);
                        if wrapped != source {
                            let cursor = tab.buffer.cursor_position().max(0) as usize;
                            let restored =
                                cursor_after_wrap(&source, cursor, &wrapped, effective_mode);
                            tab.rendering.set(true);
                            tab.buffer.set_text(&wrapped);
                            tab.buffer.place_cursor(
                                &tab.buffer
                                    .iter_at_offset(restored.min(i32::MAX as usize) as i32),
                            );
                            tab.document.borrow_mut().set_text(wrapped);
                            tab.rendering.set(false);
                            tab.render();
                        }
                    }
                    editor.apply_line_wrapping(&tab);
                    editor.remember_active_profile(&tab);
                    editor.persist_settings();
                }
            });
        }
        {
            let editor = Rc::clone(self);
            self.indent_style.connect_selected_notify(move |drop_down| {
                if let Some(tab) = editor.active_tab() {
                    tab.document.borrow_mut().indent.style = if drop_down.selected() == 0 {
                        IndentStyle::Spaces
                    } else {
                        IndentStyle::Tabs
                    };
                    editor.remember_active_profile(&tab);
                    editor.apply_tab_width(&tab);
                    editor.persist_settings();
                    editor.refresh_status();
                }
            });
        }
        {
            let editor = Rc::clone(self);
            self.indent_width.connect_value_changed(move |spin| {
                if let Some(tab) = editor.active_tab() {
                    tab.document.borrow_mut().indent.width = spin.value_as_int() as u8;
                    editor.remember_active_profile(&tab);
                    editor.apply_tab_width(&tab);
                    editor.persist_settings();
                    editor.refresh_status();
                }
            });
        }
        self.connect_mode_button(&self.automatic_mode, ModeSelection::Automatic);
        self.connect_mode_button(&self.document_mode, ModeSelection::Document);
        self.connect_mode_button(&self.code_mode, ModeSelection::Code);
        self.connect_mode_button(&self.config_mode, ModeSelection::Config);
        self.connect_mode_button(&self.dsl_mode, ModeSelection::Dsl);
        {
            let editor = Rc::clone(self);
            self.notebook.connect_switch_page(move |_, _, _| {
                glib::idle_add_local_once({
                    let editor = Rc::clone(&editor);
                    move || editor.sync_controls_from_active()
                });
            });
        }
        {
            let editor = Rc::clone(self);
            self.header_scroll
                .hadjustment()
                .connect_changed(move |_| editor.refresh_tab_overflow());
        }
        {
            let editor = Rc::downgrade(self);
            let last_width = Cell::new(0);
            self.window.add_tick_callback(move |window, _| {
                let width = window.width();
                if width != last_width.replace(width) {
                    if let Some(editor) = editor.upgrade() {
                        editor.refresh_tab_visibility();
                    } else {
                        return glib::ControlFlow::Break;
                    }
                }
                glib::ControlFlow::Continue
            });
        }
        {
            let editor = Rc::clone(self);
            self.search_entry.connect_search_changed(move |entry| {
                editor.update_search(entry.text().as_str());
            });
        }
        {
            let completion_model = gtk::ListStore::new(&[String::static_type()]);
            let completion = gtk::EntryCompletion::new();
            completion.set_model(Some(&completion_model));
            completion.set_text_column(0);
            completion.set_inline_completion(true);
            completion.set_inline_selection(true);
            completion.set_popup_completion(false);
            completion.set_popup_set_width(false);
            completion.set_popup_single_match(false);
            completion.set_minimum_key_length(1);
            self.command_entry.set_completion(Some(&completion));

            let editor = Rc::clone(self);
            let completion_model = completion_model.clone();
            let completion = completion.clone();
            self.command_entry.connect_changed(move |entry| {
                editor.command_completion_popover.popdown();
                completion_model.clear();
                for candidate in editor.command_completions(entry.text().as_str()) {
                    let row = completion_model.append();
                    completion_model.set(&row, &[(0, &candidate)]);
                }
                completion.complete();
            });
        }
        {
            let editor = Rc::clone(self);
            self.command_entry.connect_activate(move |entry| {
                editor.command_completion_popover.popdown();
                let command = entry.text().to_string();
                entry.set_text("");
                entry.set_visible(false);
                editor.status.set_visible(true);
                if let Some(tab) = editor.active_tab() {
                    tab.view.grab_focus();
                }
                editor.execute_ex_command(&command);
            });
        }
        {
            let editor = Rc::clone(self);
            let keys = gtk::EventControllerKey::new();
            keys.set_propagation_phase(gtk::PropagationPhase::Capture);
            keys.connect_key_pressed(move |_, key, _, _| {
                if key == gdk::Key::Escape {
                    editor.command_completion_popover.popdown();
                    editor.command_entry.set_text("");
                    editor.command_entry.set_visible(false);
                    editor.status.set_visible(true);
                    if let Some(tab) = editor.active_tab() {
                        tab.view.grab_focus();
                    }
                    editor.refresh_status();
                    glib::Propagation::Stop
                } else if key == gdk::Key::Tab {
                    let text = editor.command_entry.text().to_string();
                    let input =
                        typed_completion_input(&text, editor.command_entry.selection_bounds());
                    let candidates = editor.command_tab_completions(&input);
                    if let Some(completed) = tab_completion(&input, &candidates) {
                        editor.command_entry.set_text(&completed);
                        editor.command_entry.set_position(-1);
                        editor.command_completion_popover.popdown();
                    } else {
                        if text != input {
                            editor.command_entry.set_text(&input);
                            editor.command_entry.set_position(-1);
                        }
                        editor.show_command_completion_popup(&candidates);
                    }
                    glib::Propagation::Stop
                } else {
                    glib::Propagation::Proceed
                }
            });
            self.command_entry.add_controller(keys);
        }
        {
            let editor = Rc::clone(self);
            self.window.connect_close_request(move |_| {
                if editor.force_close.replace(false) {
                    glib::Propagation::Proceed
                } else {
                    let modified = editor.prepare_quit();
                    if modified.is_empty() {
                        glib::Propagation::Proceed
                    } else {
                        editor.show_unsaved_quit_alert(&modified);
                        glib::Propagation::Stop
                    }
                }
            });
        }
    }

    fn add_tab(self: &Rc<Self>, mut document: Document) {
        let profile = self
            .profiles
            .get()
            .profile(profile_kind(document.effective_mode()));
        apply_profile(&mut document, profile);
        let tab = EditorTab::new(document, Rc::clone(&self.profiles));
        let close = icon_button("window-close-symbolic", "Close tab");
        close.add_css_class("flat");
        close.add_css_class("editor-header-tab-close");
        tab.tab_header.append(&close);
        self.header_tabs.append(&tab.tab_header);
        let page = self.notebook.append_page(&tab.root, None::<&gtk::Widget>);
        self.tabs.borrow_mut().push(Rc::clone(&tab));
        self.tab_overflow_list.append(&tab.overflow_button);
        self.refresh_tab_visibility();
        self.notebook.set_current_page(Some(page));
        let adjustment = self.header_scroll.hadjustment();
        glib::idle_add_local_once(move || {
            adjustment.set_value((adjustment.upper() - adjustment.page_size()).max(0.0));
        });
        self.connect_tab_keys(&tab);
        self.apply_line_wrapping(&tab);
        {
            let editor = Rc::clone(self);
            let tab = Rc::clone(&tab);
            let view = tab.view.clone();
            let click = gtk::GestureClick::new();
            click.set_button(0);
            click.connect_released(move |gesture, _, _, _| {
                if gesture.current_button() == gdk::BUTTON_PRIMARY {
                    tab.vim.borrow_mut().enter_insert();
                    editor.command_entry.set_visible(false);
                    editor.refresh_status();
                }
            });
            view.add_controller(click);
        }
        {
            let editor = Rc::clone(self);
            let tab = Rc::clone(&tab);
            let tab_button = tab.tab_button.clone();
            tab_button.connect_clicked(move |_| {
                if let Some(index) = editor
                    .tabs
                    .borrow()
                    .iter()
                    .position(|candidate| Rc::ptr_eq(candidate, &tab))
                {
                    editor.notebook.set_current_page(Some(index as u32));
                }
            });
        }
        {
            let editor = Rc::clone(self);
            let tab = Rc::clone(&tab);
            let overflow_button = tab.overflow_button.clone();
            overflow_button.connect_clicked(move |_| {
                if let Some(index) = editor
                    .tabs
                    .borrow()
                    .iter()
                    .position(|candidate| Rc::ptr_eq(candidate, &tab))
                {
                    editor.notebook.set_current_page(Some(index as u32));
                    tab.tab_button.grab_focus();
                    tab.view.grab_focus();
                }
                editor.tab_overflow_button.popdown();
            });
        }
        {
            let editor = Rc::clone(self);
            let tab = Rc::clone(&tab);
            close.connect_clicked(move |_| editor.close_tab(&tab));
        }
        {
            let editor = Rc::clone(self);
            let tab = Rc::clone(&tab);
            let buffer = tab.buffer.clone();
            buffer.connect_changed(move |_| {
                editor.refresh_title();
                if tab.profile_changed.replace(false) {
                    editor.sync_controls_from_active();
                }
            });
        }
        tab.view.grab_focus();
        self.sync_controls_from_active();
    }

    fn replace_tab_document(&self, tab: &EditorTab, mut document: Document) {
        let effective_mode = document.effective_mode();
        let profile = self.profiles.get().profile(profile_kind(effective_mode));
        apply_profile(&mut document, profile);
        let text = document.text().to_owned();
        tab.rendering.set(true);
        *tab.document.borrow_mut() = document;
        tab.profile_mode.set(effective_mode);
        tab.buffer.set_text(&text);
        tab.buffer.place_cursor(&tab.buffer.start_iter());
        *tab.vim.borrow_mut() = VimState::default();
        tab.rendering.set(false);
        tab.update_title();
        tab.render();
        tab.view.grab_focus();
        self.sync_controls_from_active();
    }

    fn close_tab(self: &Rc<Self>, tab: &Rc<EditorTab>) {
        tab.sync_document_from_buffer();
        if tab.document.borrow().is_dirty() {
            self.show_unsaved_tab_alert(tab);
            return;
        }
        self.finish_close_tab(tab);
    }

    fn finish_close_tab(self: &Rc<Self>, tab: &Rc<EditorTab>) {
        let Some(index) = self
            .tabs
            .borrow()
            .iter()
            .position(|candidate| Rc::ptr_eq(candidate, tab))
        else {
            return;
        };
        self.remove_tab_at(index);
        if closing_last_tab_closes_editor(self.tabs.borrow().len()) {
            self.force_close.set(true);
            self.window.close();
            return;
        }
        self.refresh_tab_visibility();
        self.sync_controls_from_active();
    }

    fn show_unsaved_tab_alert(self: &Rc<Self>, tab: &Rc<EditorTab>) {
        if self.unsaved_dialog_open.replace(true) {
            return;
        }
        let title = tab.document.borrow().title();
        let title = title.trim_end_matches(" •");
        let alert = unsaved_alert(
            &self.window,
            "UNSAVED DOCUMENT",
            "Save changes before closing this tab?",
            &format!("{title} has changes that have not been saved."),
            title,
            "Discard Changes",
            "Save",
        );
        connect_alert_dismissal(self, &alert.window);
        {
            let editor = Rc::downgrade(self);
            let window = alert.window.clone();
            alert.back.connect_clicked(move |_| {
                if let Some(editor) = editor.upgrade() {
                    editor.unsaved_dialog_open.set(false);
                    tab_focus(&editor);
                }
                window.close();
            });
        }
        {
            let editor = Rc::downgrade(self);
            let tab = Rc::clone(tab);
            let window = alert.window.clone();
            alert.discard.connect_clicked(move |_| {
                if let Some(editor) = editor.upgrade() {
                    editor.unsaved_dialog_open.set(false);
                    editor.finish_close_tab(&tab);
                }
                window.close();
            });
        }
        {
            let editor = Rc::downgrade(self);
            let tab = Rc::clone(tab);
            let window = alert.window.clone();
            alert.save.connect_clicked(move |_| {
                window.close();
                if let Some(editor) = editor.upgrade() {
                    editor.unsaved_dialog_open.set(false);
                    let tab = Rc::clone(&tab);
                    let tab_to_close = Rc::clone(&tab);
                    editor.save_tab_then(tab, false, move |editor| {
                        editor.finish_close_tab(&tab_to_close);
                    });
                }
            });
        }
        alert.window.present();
    }

    fn remove_tab_at(&self, index: usize) {
        let tab = self.tabs.borrow().get(index).cloned();
        let Some(tab) = tab else {
            return;
        };
        self.notebook.remove_page(Some(index as u32));
        self.header_tabs.remove(&tab.tab_header);
        self.tab_overflow_list.remove(&tab.overflow_button);
        self.tabs.borrow_mut().remove(index);
    }

    fn prepare_quit(&self) -> Vec<String> {
        let tabs = self.tabs.borrow().clone();
        for tab in &tabs {
            tab.sync_document_from_buffer();
        }

        let dirty = tabs
            .iter()
            .map(|tab| tab.document.borrow().is_dirty())
            .collect::<Vec<_>>();
        let (clean, modified) = quit_tab_plan(&dirty);
        if modified.is_empty() {
            return Vec::new();
        }

        for index in clean.into_iter().rev() {
            self.remove_tab_at(index);
        }
        self.notebook.set_current_page(Some(0));
        self.refresh_tab_visibility();
        self.sync_controls_from_active();

        modified
            .into_iter()
            .map(|index| tabs[index].document.borrow().title())
            .collect()
    }

    fn show_unsaved_quit_alert(self: &Rc<Self>, modified: &[String]) {
        if self.unsaved_dialog_open.replace(true) {
            return;
        }
        let names = modified
            .iter()
            .map(|title| title.trim_end_matches(" •"))
            .collect::<Vec<_>>()
            .join("\n");
        let count = modified.len();
        let detail = format!(
            "Saved and unchanged tabs are already closed. {count} modified {} remain.",
            if count == 1 { "document" } else { "documents" }
        );
        let alert = unsaved_alert(
            &self.window,
            "UNSAVED WORK",
            "Save changes before closing Editor?",
            &detail,
            &names,
            "Discard All",
            "Save All",
        );
        connect_alert_dismissal(self, &alert.window);
        {
            let editor = Rc::downgrade(self);
            let window = alert.window.clone();
            alert.back.connect_clicked(move |_| {
                if let Some(editor) = editor.upgrade() {
                    editor.unsaved_dialog_open.set(false);
                    tab_focus(&editor);
                }
                window.close();
            });
        }
        {
            let editor = Rc::downgrade(self);
            let window = alert.window.clone();
            alert.discard.connect_clicked(move |_| {
                if let Some(editor) = editor.upgrade() {
                    editor.unsaved_dialog_open.set(false);
                    editor.force_close.set(true);
                    editor.window.close();
                }
                window.close();
            });
        }
        {
            let editor = Rc::downgrade(self);
            let window = alert.window.clone();
            alert.save.connect_clicked(move |_| {
                window.close();
                if let Some(editor) = editor.upgrade() {
                    editor.unsaved_dialog_open.set(false);
                    let tabs = editor.tabs.borrow().clone();
                    editor.save_tabs_then_quit(tabs);
                }
            });
        }
        alert.window.present();
    }

    fn refresh_tab_visibility(&self) {
        self.notebook.set_show_tabs(false);
        self.header_tabs.set_visible(true);
        let active = self.notebook.current_page().map(|page| page as usize);
        let tabs = self.tabs.borrow();
        let visible_count = visible_titlebar_tabs(self.window.width(), tabs.len());
        let mut visible = vec![false; tabs.len()];
        if let Some(active) = active.filter(|active| *active < tabs.len()) {
            visible[active] = true;
        }
        let mut remaining = visible_count.saturating_sub(usize::from(active.is_some()));
        for (index, is_visible) in visible.iter_mut().enumerate() {
            if remaining == 0 {
                break;
            }
            if Some(index) != active {
                *is_visible = true;
                remaining -= 1;
            }
        }
        for (index, tab) in tabs.iter().enumerate() {
            tab.tab_header.set_visible(visible[index]);
            tab.tab_status_dot.set_visible(Some(index) == active);
            if Some(index) == active {
                tab.tab_header.add_css_class("active");
            } else {
                tab.tab_header.remove_css_class("active");
            }
        }
        self.refresh_tab_overflow();
    }

    fn refresh_tab_overflow(&self) {
        let tabs = self.tabs.borrow();
        let overflowing = tabs.iter().any(|tab| !tab.tab_header.is_visible());
        self.tab_overflow_button.set_visible(overflowing);
    }

    fn active_tab(&self) -> Option<Rc<EditorTab>> {
        let page = self.notebook.current_page()? as usize;
        self.tabs.borrow().get(page).cloned()
    }

    fn open_command_line(&self) {
        self.command_completion_popover.popdown();
        self.command_entry.set_text("");
        self.status.set_visible(false);
        self.command_entry.set_visible(true);
        self.command_entry.grab_focus();
    }

    fn command_completions(&self, input: &str) -> Vec<String> {
        ex_completions(input, &self.working_directory)
    }

    fn command_tab_completions(&self, input: &str) -> Vec<String> {
        ex_tab_completions(input, &self.working_directory)
    }

    fn show_command_completion_popup(self: &Rc<Self>, candidates: &[String]) {
        while let Some(child) = self.command_completion_list.first_child() {
            self.command_completion_list.remove(&child);
        }
        if candidates.is_empty() {
            self.command_completion_popover.popdown();
            return;
        }
        for candidate in candidates {
            let display = candidate
                .split_once(char::is_whitespace)
                .map(|(_, path)| path.trim_start())
                .filter(|path| !path.is_empty())
                .unwrap_or(candidate.trim_end());
            let label = gtk::Label::new(Some(display));
            label.set_xalign(0.0);
            let button = gtk::Button::new();
            button.set_has_frame(false);
            button.set_focusable(false);
            button.set_focus_on_click(false);
            button.add_css_class("editor-command-completion-row");
            button.set_child(Some(&label));
            let editor = Rc::clone(self);
            let candidate = candidate.clone();
            button.connect_clicked(move |_| {
                editor.command_entry.set_text(&candidate);
                editor.command_entry.set_position(-1);
                editor.command_completion_popover.popdown();
                editor.command_entry.grab_focus_without_selecting();
            });
            self.command_completion_list.append(&button);
        }
        self.command_completion_popover.popup();
        self.command_entry.grab_focus_without_selecting();
    }

    fn enter_insert_mode(&self) {
        let Some(tab) = self.active_tab() else {
            return;
        };
        tab.vim.borrow_mut().enter_insert();
        self.command_completion_popover.popdown();
        self.command_entry.set_visible(false);
        self.status.set_visible(true);
        tab.view.grab_focus();
        self.refresh_status();
    }

    fn return_to_command_mode(&self) {
        let Some(tab) = self.active_tab() else {
            return;
        };
        tab.vim.borrow_mut().enter_normal();
        tab.view.set_overwrite(true);
        tab.render();
        self.mode_bar.set_visible(true);
        self.mode_label.set_label(":");
        self.command_entry.set_visible(false);
        self.status.set_visible(true);
    }

    fn execute_ex_command(self: &Rc<Self>, input: &str) {
        let command = match parse_ex_command(input) {
            Ok(command) => command,
            Err(message) => {
                self.set_status(message);
                self.return_to_command_mode();
                return;
            }
        };
        let opens_document_for_editing = command.opens_document_for_editing();
        match command {
            ExCommand::Write { path, force } => {
                self.command_write(path.as_deref(), force);
            }
            ExCommand::WriteQuit { path, force } => {
                if self.command_write(path.as_deref(), force) {
                    self.quit_active(force);
                }
            }
            ExCommand::Open { path, force } => self.command_open(path.as_deref(), force),
            ExCommand::NewTab => self.add_tab(Document::default()),
            ExCommand::SaveAs { path, force } => {
                self.command_write(Some(&path), force);
            }
            ExCommand::Quit { force } => self.quit_active(force),
            ExCommand::QuitAll { force } => self.quit_all(force),
            ExCommand::WriteQuitAll { force } => self.write_quit_all(force),
            ExCommand::Help => self.show_command_help(),
        }
        if !opens_document_for_editing {
            self.return_to_command_mode();
        }
    }

    fn command_write(&self, path: Option<&str>, force: bool) -> bool {
        let Some(tab) = self.active_tab() else {
            return false;
        };
        tab.sync_document_from_buffer();
        let requested_new_path = path.is_some();
        let path = path
            .map(PathBuf::from)
            .map(|requested| resolve_working_path(&requested, &self.working_directory))
            .or_else(|| tab.document.borrow().path().map(PathBuf::from));
        let Some(path) = path else {
            self.set_status("No file name. Use :w filename.md or Ctrl+Shift+S.");
            return false;
        };
        let current_path = tab.document.borrow().path().map(PathBuf::from);
        if should_refuse_overwrite(
            requested_new_path,
            path.exists(),
            current_path.as_ref() == Some(&path),
            force,
        ) {
            self.set_status("File already exists. Use :w! filename to overwrite it.");
            return false;
        }
        self.write_tab(&tab, path)
    }

    fn command_open(self: &Rc<Self>, path: Option<&str>, force: bool) {
        if force {
            let path = path
                .map(PathBuf::from)
                .map(|requested| resolve_working_path(&requested, &self.working_directory))
                .or_else(|| {
                    self.active_tab()
                        .and_then(|tab| tab.document.borrow().path().map(PathBuf::from))
                });
            let Some(path) = path else {
                self.set_status("No file name. Use :e! filename to replace this tab.");
                return;
            };
            match load_utf8(&path) {
                Ok(text) => {
                    let document = Document::from_text(Some(path.clone()), text);
                    if let Some(tab) = self.active_tab() {
                        self.replace_tab_document(&tab, document);
                    } else {
                        self.add_tab(document);
                    }
                    self.set_status(&format!("Opened {}", path.display()));
                }
                Err(error) => self.set_status(&format!("Open failed: {error}")),
            }
            return;
        }
        let Some(path) = path else {
            self.open_dialog();
            return;
        };
        let path = resolve_working_path(&PathBuf::from(path), &self.working_directory);
        self.open_path(path);
    }

    fn quit_active(self: &Rc<Self>, force: bool) {
        let Some(tab) = self.active_tab() else {
            return;
        };
        if self.tabs.borrow().len() == 1 {
            self.force_close.set(force);
            self.window.close();
            return;
        }
        if tab.document.borrow().is_dirty() && !force {
            self.set_status("Unsaved changes. Use :w, :wq, or :q! to discard.");
            return;
        }
        let Some(index) = self
            .tabs
            .borrow()
            .iter()
            .position(|candidate| Rc::ptr_eq(candidate, &tab))
        else {
            return;
        };
        self.notebook.remove_page(Some(index as u32));
        self.header_tabs.remove(&tab.tab_header);
        self.tab_overflow_list.remove(&tab.overflow_button);
        self.tabs.borrow_mut().remove(index);
        self.refresh_tab_visibility();
        self.sync_controls_from_active();
    }

    fn quit_all(&self, force: bool) {
        self.force_close.set(force);
        self.window.close();
    }

    fn write_quit_all(&self, _force: bool) {
        let tabs = self.tabs.borrow().clone();
        for tab in &tabs {
            tab.sync_document_from_buffer();
            let Some(path) = tab.document.borrow().path().map(PathBuf::from) else {
                self.set_status("Every tab needs a filename before :wqa. Use :saveas first.");
                return;
            };
            if !self.write_tab(tab, path) {
                return;
            }
        }
        self.force_close.set(true);
        self.window.close();
    }

    fn show_command_help(&self) {
        let dialog = gtk::MessageDialog::builder()
            .transient_for(&self.window)
            .modal(true)
            .buttons(gtk::ButtonsType::Close)
            .text("Editor command help")
            .secondary_text(
                "Insert: i, a, I, A, o, O\nMove: h/j/k/l, w/b/e/E, 0/^/$, H/M/L, gg/G/{number}G\nEdit: x, dd, dw, d$, D, cc, cw, ciw, C, S, r, J, [number]yy, yiw, [number]p/P, >>/<<, u, Ctrl+R, v\nSearch: /, n, N\nFiles: :o/:e[!] [file], :new, :tabnew, :w[!], :saveas[!], :wq[!], :q[!], :qa[!], :wqa[!]\nA trailing ! forces overwrite, replacement, or closure where that command supports it.\nYanks copy to the Outpost clipboard; deletes and changes cut to it.\nTyping (, [, \" or ' inserts a matching closer; Ctrl+E jumps to the line end.\n\nClick in the document or choose Insert to resume ordinary editing.",
            )
            .build();
        dialog.connect_response(|dialog, _| dialog.close());
        dialog.present();
    }

    fn show_emacs_easter_egg(&self) {
        const MESSAGES: [&str; 4] = [
            "Friends don't let friends use Emacs.",
            "This is a Vim-friendly neighborhood. Your modifier keys look suspicious.",
            "M-x seek-help is unavailable. Press Escape, then type :help.",
            "Emacs sequence safely contained. No Lisp interpreters were harmed.",
        ];
        let index = self.emacs_joke_index.get() % MESSAGES.len();
        self.emacs_joke_index.set(index + 1);
        let dialog = gtk::MessageDialog::builder()
            .transient_for(&self.window)
            .modal(true)
            .buttons(gtk::ButtonsType::Close)
            .text("Editor intervention")
            .secondary_text(MESSAGES[index])
            .build();
        dialog.connect_response(|dialog, _| dialog.close());
        dialog.present();
    }

    fn show_emacs_prefix_hint(&self) {
        self.mode_bar.set_visible(true);
        self.mode_label.set_label(":");
        self.set_status(
            "Emacs prefix detected. Friends don't let friends finish this chord. Ctrl+F/S/C?",
        );
    }

    fn connect_tab_keys(self: &Rc<Self>, tab: &Rc<EditorTab>) {
        let keys = gtk::EventControllerKey::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        let editor = Rc::clone(self);
        let controlled_tab = Rc::clone(tab);
        keys.connect_key_pressed(move |_, key, _, modifiers| {
            let control = modifiers.contains(gdk::ModifierType::CONTROL_MASK);
            let shift = modifiers.contains(gdk::ModifierType::SHIFT_MASK);
            let alt = modifiers.contains(gdk::ModifierType::ALT_MASK);
            let lowered = key.to_unicode().map(|value| value.to_ascii_lowercase());

            if let Some(character) = lowered {
                let was_prefix = controlled_tab.emacs_prefix.get();
                let mut prefix = was_prefix;
                if distinctive_emacs_sequence(&mut prefix, character, control, alt) {
                    controlled_tab.emacs_prefix.set(prefix);
                    editor.refresh_status();
                    editor.show_emacs_easter_egg();
                    return glib::Propagation::Stop;
                }
                controlled_tab.emacs_prefix.set(prefix);
                if !was_prefix && prefix {
                    editor.show_emacs_prefix_hint();
                    return glib::Propagation::Stop;
                }
                if was_prefix && !prefix {
                    editor.refresh_status();
                }
            }
            if control && let Some(character) = lowered {
                match character {
                    'e' if controlled_tab.vim.borrow().mode == VimMode::Insert => {
                        controlled_tab.view.emit_move_cursor(
                            gtk::MovementStep::DisplayLineEnds,
                            1,
                            false,
                        );
                        return glib::Propagation::Stop;
                    }
                    's' => {
                        editor.save_active(shift);
                        return glib::Propagation::Stop;
                    }
                    'o' => {
                        editor.open_dialog();
                        return glib::Propagation::Stop;
                    }
                    'n' | 't' => {
                        editor.add_tab(Document::default());
                        return glib::Propagation::Stop;
                    }
                    'f' => {
                        editor.search_bar.set_search_mode(true);
                        editor.search_entry.grab_focus();
                        return glib::Propagation::Stop;
                    }
                    'z' if shift => {
                        controlled_tab.buffer.redo();
                        return glib::Propagation::Stop;
                    }
                    'z' => {
                        controlled_tab.buffer.undo();
                        return glib::Propagation::Stop;
                    }
                    'y' => {
                        controlled_tab.buffer.redo();
                        return glib::Propagation::Stop;
                    }
                    _ => {}
                }
            }

            if (key == gdk::Key::Return || key == gdk::Key::KP_Enter)
                && controlled_tab.vim.borrow().mode == VimMode::Insert
            {
                editor.insert_newline(&controlled_tab);
                controlled_tab.keep_cursor_visible();
                return glib::Propagation::Stop;
            }
            if (key == gdk::Key::Tab || key == gdk::Key::ISO_Left_Tab)
                && controlled_tab.vim.borrow().mode == VimMode::Insert
            {
                let reverse = shift || key == gdk::Key::ISO_Left_Tab;
                if !editor.navigate_table_cell(&controlled_tab, reverse) {
                    editor.adjust_indentation(&controlled_tab, reverse);
                }
                return glib::Propagation::Stop;
            }

            let Some(character) = key.to_unicode() else {
                return glib::Propagation::Proceed;
            };
            let previous_mode = controlled_tab.vim.borrow().mode;
            if previous_mode == VimMode::Insert {
                if character == '`' && editor.insert_fence_pair(&controlled_tab) {
                    return glib::Propagation::Stop;
                }
                if character == '}' && editor.insert_dedented_closing_brace(&controlled_tab) {
                    return glib::Propagation::Stop;
                }
                if editor.insert_or_skip_pair(&controlled_tab, character) {
                    return glib::Propagation::Stop;
                }
            }
            if previous_mode == VimMode::Normal && character == ':' {
                editor.open_command_line();
                return glib::Propagation::Stop;
            }
            let command = controlled_tab.vim.borrow_mut().handle(character, control);
            if let Some(command) = command {
                editor.apply_vim_command(&controlled_tab, command, previous_mode);
                editor.refresh_status();
                return glib::Propagation::Stop;
            }
            if previous_mode != VimMode::Insert && !control {
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        tab.view.add_controller(keys);
    }

    fn insert_dedented_closing_brace(&self, tab: &EditorTab) -> bool {
        if tab.buffer.has_selection() {
            return false;
        }
        let cursor = tab.buffer.iter_at_offset(tab.buffer.cursor_position());
        let mut line_start = cursor;
        line_start.set_line_offset(0);
        let prefix = tab.buffer.text(&line_start, &cursor, true).to_string();
        let Some(replacement) = dedent_closing_prefix(&prefix, tab.document.borrow().indent) else {
            return false;
        };
        let mut end = cursor;
        tab.buffer.delete(&mut line_start, &mut end);
        tab.buffer.insert(&mut line_start, &replacement);
        tab.buffer.insert(&mut line_start, "}");
        true
    }

    fn insert_fence_pair(&self, tab: &EditorTab) -> bool {
        if tab.buffer.has_selection() {
            return false;
        }
        let cursor = tab.buffer.iter_at_offset(tab.buffer.cursor_position());
        let mut line_start = cursor;
        line_start.set_line_offset(0);
        let line_prefix = tab.buffer.text(&line_start, &cursor, true).to_string();
        let source_before_line = tab
            .buffer
            .text(&tab.buffer.start_iter(), &line_start, true)
            .to_string();
        if !should_pair_fence(&source_before_line, &line_prefix) {
            return false;
        }
        let Some((completion, cursor_forward)) = fence_block_completion(&line_prefix) else {
            return false;
        };
        let target = tab.buffer.cursor_position() + cursor_forward as i32;
        tab.buffer.insert_at_cursor(&completion);
        let cursor = tab.buffer.iter_at_offset(target);
        tab.buffer.place_cursor(&cursor);
        true
    }

    fn insert_or_skip_pair(&self, tab: &EditorTab, typed: char) -> bool {
        if tab.buffer.has_selection() {
            return false;
        }
        let source = tab
            .buffer
            .text(&tab.buffer.start_iter(), &tab.buffer.end_iter(), true)
            .to_string();
        let offset = tab.buffer.cursor_position().max(0) as usize;
        let previous = offset
            .checked_sub(1)
            .and_then(|index| source.chars().nth(index));
        let next = source.chars().nth(offset);
        match pair_action(typed, previous, next) {
            PairAction::Insert(closing) => {
                tab.buffer.insert_at_cursor(&format!("{typed}{closing}"));
                tab.view
                    .emit_move_cursor(gtk::MovementStep::LogicalPositions, -1, false);
                true
            }
            PairAction::Skip => {
                tab.view
                    .emit_move_cursor(gtk::MovementStep::LogicalPositions, 1, false);
                true
            }
            PairAction::None => false,
        }
    }

    fn insert_newline(&self, tab: &EditorTab) {
        let cursor_offset = tab.buffer.cursor_position();
        let cursor = tab.buffer.iter_at_offset(cursor_offset);
        let mut line_start = cursor;
        line_start.set_line_offset(0);
        let line = tab.buffer.text(&line_start, &cursor, true).to_string();
        let source_before_line = tab
            .buffer
            .text(&tab.buffer.start_iter(), &line_start, true)
            .to_string();
        let mut line_end = cursor;
        line_end.forward_to_line_end();
        let line_after = tab.buffer.text(&cursor, &line_end, true).to_string();
        let source_after = tab
            .buffer
            .text(&cursor, &tab.buffer.end_iter(), true)
            .to_string();
        if let Some(offset) = prebuilt_fence_body_offset(&line, &source_after) {
            let target = tab
                .buffer
                .iter_at_offset(cursor_offset.saturating_add(offset as i32));
            tab.buffer.place_cursor(&target);
            return;
        }
        if let Some((text, cursor_back)) = paired_fence_newline(&line, &line_after) {
            tab.buffer.insert_at_cursor(&text);
            tab.view
                .emit_move_cursor(gtk::MovementStep::LogicalPositions, -cursor_back, false);
            return;
        }
        let document = tab.document.borrow();
        if !document.auto_indent {
            drop(document);
            tab.buffer.insert_at_cursor("\n");
            return;
        }
        if let Some((text, cursor_back)) = table_newline(&source_before_line, &line, &line_after) {
            drop(document);
            tab.buffer.insert_at_cursor(&text);
            tab.view
                .emit_move_cursor(gtk::MovementStep::LogicalPositions, -cursor_back, false);
            return;
        }
        let settings = document.indent;
        drop(document);
        match newline_action(&line, settings) {
            NewlineAction::Insert(text) => tab.buffer.insert_at_cursor(&text),
            NewlineAction::EndList { remove_chars } => {
                let mut end = line_start;
                end.forward_chars(remove_chars as i32);
                tab.buffer.delete(&mut line_start, &mut end);
            }
        }
    }

    fn adjust_indentation(&self, tab: &EditorTab, remove: bool) {
        let settings = tab.document.borrow().indent;
        if let Some((mut start, mut end)) = tab.buffer.selection_bounds() {
            start.set_line_offset(0);
            if end.line_offset() != 0 {
                end.forward_to_line_end();
            }
            let source = tab.buffer.text(&start, &end, true).to_string();
            let replacement = if remove {
                outpost_editor::editing::unindent_lines(&source, settings)
            } else {
                outpost_editor::editing::indent_lines(&source, settings)
            };
            tab.buffer.delete(&mut start, &mut end);
            tab.buffer.insert(&mut start, &replacement);
        } else {
            let cursor = tab.buffer.iter_at_offset(tab.buffer.cursor_position());
            let mut start = cursor;
            start.set_line_offset(0);
            let mut end = cursor;
            end.forward_to_line_end();
            let line = tab.buffer.text(&start, &end, true).to_string();
            if is_list_item(&line) {
                if remove {
                    let indent: String = line
                        .chars()
                        .take_while(|character| character.is_whitespace())
                        .collect();
                    let replacement = outpost_editor::editing::unindent_lines(&indent, settings);
                    let mut indent_end = start;
                    indent_end.forward_chars(indent.chars().count() as i32);
                    tab.buffer.delete(&mut start, &mut indent_end);
                    tab.buffer.insert(&mut start, &replacement);
                } else {
                    tab.buffer.insert(&mut start, &settings.unit());
                }
            } else if remove {
                let prefix = tab.buffer.text(&start, &cursor, true).to_string();
                let replacement = outpost_editor::editing::unindent_lines(&prefix, settings);
                tab.buffer.delete(&mut start, &mut cursor.clone());
                tab.buffer.insert(&mut start, &replacement);
            } else {
                tab.buffer.insert_at_cursor(&settings.unit());
            }
        }
    }

    fn navigate_table_cell(&self, tab: &EditorTab, reverse: bool) -> bool {
        if tab.buffer.has_selection() {
            return false;
        }
        let source = tab
            .buffer
            .text(&tab.buffer.start_iter(), &tab.buffer.end_iter(), true)
            .to_string();
        let cursor = tab.buffer.cursor_position().max(0) as usize;
        let Some(action) = table_tab_action(&source, cursor, reverse) else {
            return false;
        };
        match action {
            TableTabAction::MoveTo(offset) => {
                let target = tab
                    .buffer
                    .iter_at_offset(offset.min(i32::MAX as usize) as i32);
                tab.buffer.place_cursor(&target);
            }
            TableTabAction::InsertRow {
                offset,
                text,
                cursor,
            } => {
                let mut insertion = tab
                    .buffer
                    .iter_at_offset(offset.min(i32::MAX as usize) as i32);
                tab.buffer.insert(&mut insertion, &text);
                let target = tab
                    .buffer
                    .iter_at_offset(cursor.min(i32::MAX as usize) as i32);
                tab.buffer.place_cursor(&target);
            }
        }
        true
    }

    fn apply_vim_command(&self, tab: &EditorTab, command: VimCommand, previous_mode: VimMode) {
        let extend = tab.vim.borrow().mode == VimMode::Visual;
        match command {
            VimCommand::EnterInsert => {}
            VimCommand::EnterInsertAfter => {
                tab.view
                    .emit_move_cursor(gtk::MovementStep::LogicalPositions, 1, false)
            }
            VimCommand::EnterInsertLineStart => {
                tab.view
                    .emit_move_cursor(gtk::MovementStep::DisplayLineEnds, -1, false)
            }
            VimCommand::EnterInsertLineEnd => {
                tab.view
                    .emit_move_cursor(gtk::MovementStep::DisplayLineEnds, 1, false)
            }
            VimCommand::EnterNormal => {
                let source = tab
                    .buffer
                    .text(&tab.buffer.start_iter(), &tab.buffer.end_iter(), true)
                    .to_string();
                let current = tab.buffer.cursor_position().max(0) as usize;
                let offset = if previous_mode == VimMode::Insert {
                    vim_normal_cursor(&source, current)
                } else {
                    current
                };
                let cursor = tab
                    .buffer
                    .iter_at_offset(offset.min(i32::MAX as usize) as i32);
                tab.buffer.place_cursor(&cursor);
            }
            VimCommand::EnterVisual => {}
            VimCommand::MoveLeft(count) => tab.view.emit_move_cursor(
                gtk::MovementStep::LogicalPositions,
                -(count as i32),
                extend,
            ),
            VimCommand::MoveRight(count) => {
                tab.view
                    .emit_move_cursor(gtk::MovementStep::LogicalPositions, count as i32, extend)
            }
            VimCommand::MoveUp(count) => {
                tab.view
                    .emit_move_cursor(gtk::MovementStep::DisplayLines, -(count as i32), extend)
            }
            VimCommand::MoveDown(count) => {
                tab.view
                    .emit_move_cursor(gtk::MovementStep::DisplayLines, count as i32, extend)
            }
            VimCommand::LineStart => {
                tab.view
                    .emit_move_cursor(gtk::MovementStep::DisplayLineEnds, -1, extend)
            }
            VimCommand::FirstNonBlank => self.move_first_nonblank(tab, extend),
            VimCommand::LineEnd => {
                tab.view
                    .emit_move_cursor(gtk::MovementStep::DisplayLineEnds, 1, extend)
            }
            VimCommand::WordForward(count) => {
                tab.view
                    .emit_move_cursor(gtk::MovementStep::Words, count as i32, extend)
            }
            VimCommand::WordBackward(count) => {
                tab.view
                    .emit_move_cursor(gtk::MovementStep::Words, -(count as i32), extend)
            }
            VimCommand::WordEnd { count, big } => self.move_word_end(tab, count, big, extend),
            VimCommand::ViewTop => self.move_to_visible_line(tab, 0.0),
            VimCommand::ViewMiddle => self.move_to_visible_line(tab, 0.5),
            VimCommand::ViewBottom => self.move_to_visible_line(tab, 1.0),
            VimCommand::GoToLine(line) => {
                let last = tab.buffer.line_count().saturating_sub(1) as usize;
                let target = line.saturating_sub(1).min(last);
                let mut cursor = tab.buffer.start_iter();
                cursor.forward_lines(target as i32);
                tab.buffer.place_cursor(&cursor);
                tab.view.scroll_mark_onscreen(&tab.buffer.get_insert());
            }
            VimCommand::GoToLastLine => {
                let mut cursor = tab.buffer.end_iter();
                cursor.set_line_offset(0);
                tab.buffer.place_cursor(&cursor);
                tab.view.scroll_mark_onscreen(&tab.buffer.get_insert());
            }
            VimCommand::DeleteChar(count) => {
                let source = tab
                    .buffer
                    .text(&tab.buffer.start_iter(), &tab.buffer.end_iter(), true)
                    .to_string();
                let cursor = tab.buffer.cursor_position().max(0) as usize;
                let range = vim_delete_char_range(&source, cursor, count);
                let mut start = tab
                    .buffer
                    .iter_at_offset(range.start.min(i32::MAX as usize) as i32);
                let mut end = tab
                    .buffer
                    .iter_at_offset(range.end.min(i32::MAX as usize) as i32);
                let text = tab.buffer.text(&start, &end, true).to_string();
                self.store_register(tab, text, false);
                tab.buffer.delete(&mut start, &mut end);
                let updated = tab
                    .buffer
                    .text(&tab.buffer.start_iter(), &tab.buffer.end_iter(), true)
                    .to_string();
                let cursor = vim_cursor_after_delete(&updated, range.start);
                let cursor = tab
                    .buffer
                    .iter_at_offset(cursor.min(i32::MAX as usize) as i32);
                tab.buffer.place_cursor(&cursor);
            }
            VimCommand::DeleteLine(count) => {
                let source = tab
                    .buffer
                    .text(&tab.buffer.start_iter(), &tab.buffer.end_iter(), true)
                    .to_string();
                let cursor = tab.buffer.cursor_position().max(0) as usize;
                let range = vim_delete_line_range(&source, cursor, count);
                let mut start = tab
                    .buffer
                    .iter_at_offset(range.start.min(i32::MAX as usize) as i32);
                let mut end = tab
                    .buffer
                    .iter_at_offset(range.end.min(i32::MAX as usize) as i32);
                let text = vim_linewise_register_text(&source, range.clone());
                self.store_register(tab, text, true);
                tab.buffer.delete(&mut start, &mut end);
                let updated = tab
                    .buffer
                    .text(&tab.buffer.start_iter(), &tab.buffer.end_iter(), true)
                    .to_string();
                let cursor = vim_cursor_after_delete(&updated, range.start);
                let cursor = tab
                    .buffer
                    .iter_at_offset(cursor.min(i32::MAX as usize) as i32);
                tab.buffer.place_cursor(&cursor);
            }
            VimCommand::DeleteWord(count) => self.delete_word(tab, count, false),
            VimCommand::DeleteToLineEnd => self.delete_to_line_end(tab, false),
            VimCommand::ChangeWord(count) => self.delete_word(tab, count, true),
            VimCommand::ChangeInnerWord => self.change_inner_word(tab),
            VimCommand::ChangeToLineEnd => self.delete_to_line_end(tab, true),
            VimCommand::SubstituteLine => self.substitute_line(tab),
            VimCommand::ReplaceChar(replacement) => {
                let mut start = tab.buffer.iter_at_offset(tab.buffer.cursor_position());
                let mut end = start;
                if end.forward_char() {
                    tab.buffer.delete(&mut start, &mut end);
                    tab.buffer.insert(&mut start, &replacement.to_string());
                }
            }
            VimCommand::JoinLines(count) => self.join_lines(tab, count),
            VimCommand::OpenBelow => {
                let mut cursor = tab.buffer.iter_at_offset(tab.buffer.cursor_position());
                cursor.forward_to_line_end();
                tab.buffer.place_cursor(&cursor);
                self.insert_newline(tab);
                tab.vim.borrow_mut().mode = VimMode::Insert;
            }
            VimCommand::OpenAbove => {
                let mut cursor = tab.buffer.iter_at_offset(tab.buffer.cursor_position());
                cursor.set_line_offset(0);
                let line = tab
                    .buffer
                    .text(
                        &cursor,
                        &{
                            let mut end = cursor;
                            end.forward_to_line_end();
                            end
                        },
                        true,
                    )
                    .to_string();
                let indent: String = line
                    .chars()
                    .take_while(|character| character.is_whitespace())
                    .collect();
                tab.buffer.insert(&mut cursor, &format!("{indent}\n"));
                tab.buffer.place_cursor(&cursor);
                tab.vim.borrow_mut().mode = VimMode::Insert;
            }
            VimCommand::Paste { before, count } => {
                if let Some((text, linewise)) = tab.yank_register.borrow().as_ref() {
                    if *linewise {
                        let source = tab
                            .buffer
                            .text(&tab.buffer.start_iter(), &tab.buffer.end_iter(), true)
                            .to_string();
                        let paste = vim_linewise_paste(
                            &source,
                            tab.buffer.cursor_position().max(0) as usize,
                            text,
                            before,
                            count,
                        );
                        let mut position = tab
                            .buffer
                            .iter_at_offset(paste.offset.min(i32::MAX as usize) as i32);
                        tab.buffer.insert(&mut position, &paste.text);
                        let cursor = tab
                            .buffer
                            .iter_at_offset(paste.cursor.min(i32::MAX as usize) as i32);
                        tab.buffer.place_cursor(&cursor);
                    } else {
                        let repeated = text.repeat(count);
                        let mut position = tab.buffer.iter_at_offset(tab.buffer.cursor_position());
                        if !before {
                            position.forward_char();
                        }
                        tab.buffer.insert(&mut position, &repeated);
                    }
                } else {
                    let mut position = tab.buffer.iter_at_offset(tab.buffer.cursor_position());
                    if !before {
                        position.forward_char();
                    }
                    tab.buffer
                        .paste_clipboard(&tab.view.clipboard(), Some(&position), true);
                }
            }
            VimCommand::Yank(count) => {
                let cursor = tab.buffer.iter_at_offset(tab.buffer.cursor_position());
                let mut start = cursor;
                start.set_line_offset(0);
                let mut end = start;
                if !end.forward_lines(count.min(i32::MAX as usize) as i32) {
                    end.forward_to_line_end();
                }
                let mut text = tab.buffer.text(&start, &end, true).to_string();
                if !text.ends_with('\n') {
                    text.push('\n');
                }
                self.store_register(tab, text, true);
                tab.buffer.place_cursor(&cursor);
            }
            VimCommand::YankInnerWord => self.yank_inner_word(tab),
            VimCommand::Indent { remove, count } => self.indent_current_lines(tab, remove, count),
            VimCommand::Search => {
                self.search_bar.set_search_mode(true);
                self.search_entry.grab_focus();
            }
            VimCommand::SearchNext { reverse } => self.move_search(tab, !reverse),
            VimCommand::Undo => tab.buffer.undo(),
            VimCommand::Redo => tab.buffer.redo(),
        }
    }

    fn enter_insert_after_change(&self, tab: &EditorTab) {
        tab.vim.borrow_mut().enter_insert();
        tab.view.grab_focus();
    }

    fn move_first_nonblank(&self, tab: &EditorTab, extend: bool) {
        let origin = tab.buffer.iter_at_offset(tab.buffer.cursor_position());
        let mut target = origin;
        target.set_line_offset(0);
        while !target.ends_line() && target.char().is_whitespace() {
            target.forward_char();
        }
        if extend {
            tab.buffer.select_range(&target, &origin);
        } else {
            tab.buffer.place_cursor(&target);
        }
    }

    fn move_word_end(&self, tab: &EditorTab, count: usize, big: bool, extend: bool) {
        let origin = tab.buffer.iter_at_offset(tab.buffer.cursor_position());
        let mut target = origin;
        for _ in 0..count {
            if big {
                while !target.is_end() && target.char().is_whitespace() {
                    target.forward_char();
                }
                while !target.is_end() && !target.char().is_whitespace() {
                    target.forward_char();
                }
                target.backward_char();
            } else {
                target.forward_word_end();
            }
        }
        if extend {
            tab.buffer.select_range(&target, &origin);
        } else {
            tab.buffer.place_cursor(&target);
        }
    }

    fn move_to_visible_line(&self, tab: &EditorTab, fraction: f64) {
        let rect = tab.view.visible_rect();
        let height = rect.height().saturating_sub(1);
        let y = rect.y() + (f64::from(height) * fraction) as i32;
        if let Some(mut target) = tab.view.iter_at_location(rect.x(), y) {
            target.set_line_offset(0);
            tab.buffer.place_cursor(&target);
            tab.view.scroll_mark_onscreen(&tab.buffer.get_insert());
        }
    }

    fn delete_word(&self, tab: &EditorTab, count: usize, enter_insert: bool) {
        let mut start = tab.buffer.iter_at_offset(tab.buffer.cursor_position());
        let mut end = start;
        for _ in 0..count {
            end.forward_word_end();
        }
        let text = tab.buffer.text(&start, &end, true).to_string();
        self.store_register(tab, text, false);
        tab.buffer.delete(&mut start, &mut end);
        if enter_insert {
            self.enter_insert_after_change(tab);
        }
    }

    fn delete_to_line_end(&self, tab: &EditorTab, enter_insert: bool) {
        let mut start = tab.buffer.iter_at_offset(tab.buffer.cursor_position());
        let mut end = start;
        end.forward_to_line_end();
        let text = tab.buffer.text(&start, &end, true).to_string();
        self.store_register(tab, text, false);
        tab.buffer.delete(&mut start, &mut end);
        if enter_insert {
            self.enter_insert_after_change(tab);
        }
    }

    fn word_bounds(&self, tab: &EditorTab) -> (gtk::TextIter, gtk::TextIter) {
        let cursor = tab.buffer.iter_at_offset(tab.buffer.cursor_position());
        let mut start = cursor;
        let mut end = cursor;
        if !start.starts_word() {
            start.backward_word_start();
        }
        if !end.ends_word() {
            end.forward_word_end();
        }
        (start, end)
    }

    fn change_inner_word(&self, tab: &EditorTab) {
        let (mut start, mut end) = self.word_bounds(tab);
        let text = tab.buffer.text(&start, &end, true).to_string();
        self.store_register(tab, text, false);
        tab.buffer.delete(&mut start, &mut end);
        self.enter_insert_after_change(tab);
    }

    fn yank_inner_word(&self, tab: &EditorTab) {
        let cursor = tab.buffer.iter_at_offset(tab.buffer.cursor_position());
        let (start, end) = self.word_bounds(tab);
        let text = tab.buffer.text(&start, &end, true).to_string();
        self.store_register(tab, text, false);
        tab.buffer.place_cursor(&cursor);
    }

    fn substitute_line(&self, tab: &EditorTab) {
        let mut start = tab.buffer.iter_at_offset(tab.buffer.cursor_position());
        start.set_line_offset(0);
        let mut end = start;
        end.forward_to_line_end();
        let text = tab.buffer.text(&start, &end, true).to_string();
        self.store_register(tab, text, false);
        tab.buffer.delete(&mut start, &mut end);
        self.enter_insert_after_change(tab);
    }

    fn store_register(&self, tab: &EditorTab, text: String, linewise: bool) {
        if text.is_empty() {
            return;
        }
        tab.view.clipboard().set_text(&text);
        tab.yank_register.replace(Some((text, linewise)));
    }

    fn join_lines(&self, tab: &EditorTab, count: usize) {
        for _ in 0..count {
            let mut end = tab.buffer.iter_at_offset(tab.buffer.cursor_position());
            end.forward_to_line_end();
            let mut next = end;
            if !next.forward_char() {
                break;
            }
            while !next.ends_line() && next.char().is_whitespace() {
                next.forward_char();
            }
            tab.buffer.delete(&mut end, &mut next);
            tab.buffer.insert(&mut end, " ");
        }
    }

    fn indent_current_lines(&self, tab: &EditorTab, remove: bool, count: usize) {
        let cursor = tab.buffer.iter_at_offset(tab.buffer.cursor_position());
        let mut start = cursor;
        start.set_line_offset(0);
        let mut end = start;
        if !end.forward_lines(count.min(i32::MAX as usize) as i32) {
            end.forward_to_line_end();
        }
        tab.buffer.select_range(&start, &end);
        self.adjust_indentation(tab, remove);
        let mut restored = tab
            .buffer
            .iter_at_line(cursor.line())
            .unwrap_or_else(|| tab.buffer.start_iter());
        restored.set_line_offset(0);
        tab.buffer.place_cursor(&restored);
    }

    fn move_search(&self, tab: &EditorTab, forward: bool) {
        let query = self.search_entry.text();
        if query.is_empty() {
            self.search_bar.set_search_mode(true);
            self.search_entry.grab_focus();
            return;
        }
        let source = tab
            .buffer
            .text(&tab.buffer.start_iter(), &tab.buffer.end_iter(), true)
            .to_string();
        let cursor = tab.buffer.cursor_position().max(0) as usize;
        let cursor_byte = source
            .char_indices()
            .nth(cursor)
            .map_or(source.len(), |(offset, _)| offset);
        let target = if forward {
            let next_byte = source
                .char_indices()
                .nth(cursor.saturating_add(1))
                .map_or(source.len(), |(offset, _)| offset);
            source[next_byte..]
                .find(query.as_str())
                .map(|offset| next_byte + offset)
                .or_else(|| source.find(query.as_str()))
        } else {
            source[..cursor_byte]
                .rfind(query.as_str())
                .or_else(|| source.rfind(query.as_str()))
        };
        if let Some(byte_offset) = target {
            let character_offset = source[..byte_offset].chars().count() as i32;
            let target = tab.buffer.iter_at_offset(character_offset);
            tab.buffer.place_cursor(&target);
            tab.view.scroll_mark_onscreen(&tab.buffer.get_insert());
        }
    }

    fn open_dialog(self: &Rc<Self>) {
        let dialog = gtk::FileChooserDialog::new(
            Some("Open Document"),
            Some(&self.window),
            gtk::FileChooserAction::Open,
            &[
                ("Cancel", gtk::ResponseType::Cancel),
                ("Open", gtk::ResponseType::Accept),
            ],
        );
        let folder = self.working_directory.clone();
        let _ = dialog.set_current_folder(Some(&gio::File::for_path(folder)));
        let editor = Rc::clone(self);
        dialog.run_async(move |dialog, response| {
            if response == gtk::ResponseType::Accept
                && let Some(path) = dialog.file().and_then(|file| file.path())
            {
                editor.open_path(path);
            }
            dialog.close();
        });
        dialog.present();
    }

    fn save_active(self: &Rc<Self>, force_dialog: bool) {
        let Some(tab) = self.active_tab() else {
            return;
        };
        self.save_tab_then(tab, force_dialog, |_| {});
    }

    fn save_tab_then<F>(self: &Rc<Self>, tab: Rc<EditorTab>, force_dialog: bool, after_save: F)
    where
        F: FnOnce(&Rc<Self>) + 'static,
    {
        tab.sync_document_from_buffer();
        if !force_dialog && let Some(path) = tab.document.borrow().path().map(PathBuf::from) {
            if self.write_tab(&tab, path) {
                after_save(self);
            }
            return;
        }
        let dialog = gtk::FileChooserDialog::new(
            Some("Save Document"),
            Some(&self.window),
            gtk::FileChooserAction::Save,
            &[
                ("Cancel", gtk::ResponseType::Cancel),
                ("Save", gtk::ResponseType::Accept),
            ],
        );
        let folder = self.working_directory.clone();
        let _ = dialog.set_current_folder(Some(&gio::File::for_path(folder)));
        let suggested = tab.document.borrow().title().replace(" •", "");
        dialog.set_current_name(if suggested == "Untitled" {
            "Untitled.md"
        } else {
            &suggested
        });
        let editor = Rc::clone(self);
        dialog.run_async(move |dialog, response| {
            if response == gtk::ResponseType::Accept
                && let Some(path) = dialog.file().and_then(|file| file.path())
                && editor.write_tab(&tab, path)
            {
                after_save(&editor);
            }
            dialog.close();
        });
        dialog.present();
    }

    fn save_tabs_then_quit(self: &Rc<Self>, mut tabs: Vec<Rc<EditorTab>>) {
        if tabs.is_empty() {
            self.force_close.set(true);
            self.window.close();
            return;
        }
        let tab = tabs.remove(0);
        self.save_tab_then(tab, false, move |editor| {
            editor.save_tabs_then_quit(tabs);
        });
    }

    fn open_path(self: &Rc<Self>, path: PathBuf) {
        match load_utf8(&path) {
            Ok(text) => {
                let document = Document::from_text(Some(path), text);
                if let Some(tab) = self
                    .active_tab()
                    .filter(|tab| tab.document.borrow().is_empty_untitled())
                {
                    self.replace_tab_document(&tab, document);
                } else {
                    self.add_tab(document);
                }
            }
            Err(error) => self.set_status(&format!("Open failed: {error}")),
        }
    }

    fn write_tab(&self, tab: &EditorTab, path: PathBuf) -> bool {
        let text = tab.document.borrow().text().to_owned();
        match save_atomic(&path, &text) {
            Ok(()) => {
                let mut document = tab.document.borrow_mut();
                document.set_path(path.clone());
                document.mark_saved();
                drop(document);
                tab.update_title();
                tab.render();
                self.refresh_title();
                self.set_status(&format!("Saved {}", path.display()));
                true
            }
            Err(error) => {
                self.set_status(&format!("Save failed: {error}"));
                false
            }
        }
    }

    fn update_search(&self, query: &str) {
        let Some(tab) = self.active_tab() else {
            return;
        };
        let start = tab.buffer.start_iter();
        let end = tab.buffer.end_iter();
        tab.buffer.remove_tag_by_name("search", &start, &end);
        if query.is_empty() {
            return;
        }
        let source = tab.buffer.text(&start, &end, true).to_string();
        for (byte_start, _) in source.match_indices(query) {
            let char_start = source[..byte_start].chars().count();
            let char_end = char_start + query.chars().count();
            apply_named(&tab.buffer, "search", char_start, char_end);
        }
    }

    fn sync_controls_from_active(&self) {
        let Some(tab) = self.active_tab() else {
            return;
        };
        let (live_rendering, wrap_mode, auto_indent, indent, mode, effective_mode) = {
            let document = tab.document.borrow();
            (
                document.live_rendering,
                document.wrap_mode,
                document.auto_indent,
                document.indent,
                document.mode,
                document.effective_mode(),
            )
        };
        self.live_toggle.set_active(live_rendering);
        self.wrap_mode.set_selected(wrap_mode.selected());
        self.auto_indent_toggle.set_active(auto_indent);
        self.indent_style
            .set_selected(u32::from(indent.style == IndentStyle::Tabs));
        self.indent_width.set_value(f64::from(indent.width));
        self.apply_tab_width(&tab);
        self.apply_line_wrapping(&tab);
        match mode {
            ModeSelection::Automatic => self.automatic_mode.set_active(true),
            ModeSelection::Document => self.document_mode.set_active(true),
            ModeSelection::Code => self.code_mode.set_active(true),
            ModeSelection::Config => self.config_mode.set_active(true),
            ModeSelection::Dsl => self.dsl_mode.set_active(true),
        }
        self.mode_summary.set_label(mode_summary(effective_mode));
        self.refresh_title();
        self.refresh_status();
    }

    fn refresh_title(&self) {
        self.window.set_title(Some("Outpost Editor"));
        self.refresh_tab_visibility();
        if let Some(tab) = self.active_tab() {
            let document = tab.document.borrow();
            self.mode_summary
                .set_label(mode_summary(document.effective_mode()));
        }
    }

    fn refresh_status(&self) {
        let Some(tab) = self.active_tab() else {
            return;
        };
        let mode = tab.vim.borrow().mode;
        tab.view.set_overwrite(mode != VimMode::Insert);
        tab.render();
        if mode == VimMode::Insert {
            self.mode_bar.set_visible(false);
            return;
        }
        self.mode_bar.set_visible(true);
        self.mode_label.set_label(":");
        self.command_entry.set_visible(false);
        self.status.set_visible(true);
        let message = if mode == VimMode::Visual {
            "Raw source • Visual selection • Esc: Command • click or i: Insert"
        } else {
            "Raw source • Commands: / search • :o file open • :help for the complete list"
        };
        self.status.set_label(message);
    }

    fn set_status(&self, message: &str) {
        self.command_entry.set_visible(false);
        self.status.set_visible(true);
        self.status.set_label(message);
    }

    fn persist_settings(&self) {
        if let Err(error) = self.profiles.get().save() {
            self.set_status(&format!("Could not save editor preferences: {error}"));
        }
    }

    fn remember_active_profile(&self, tab: &EditorTab) {
        let document = tab.document.borrow();
        let mut profiles = self.profiles.get();
        profiles.set_profile(
            profile_kind(document.effective_mode()),
            EditorProfile {
                indent: document.indent,
                auto_indent: document.auto_indent,
                wrap_mode: document.wrap_mode,
            },
        );
        self.profiles.set(profiles);
    }

    fn apply_active_mode_profile(&self, tab: &EditorTab) {
        let effective_mode = tab.document.borrow().effective_mode();
        let profile = self.profiles.get().profile(profile_kind(effective_mode));
        apply_profile(&mut tab.document.borrow_mut(), profile);
        tab.profile_mode.set(effective_mode);
        self.apply_tab_width(tab);
        self.apply_line_wrapping(tab);
    }

    fn apply_tab_width(&self, tab: &EditorTab) {
        let width = i32::from(tab.document.borrow().indent.width.clamp(1, 8));
        let mut tabs = pango::TabArray::new(1, true);
        tabs.set_tab(0, pango::TabAlign::Left, width * 8);
        tab.view.set_tabs(&tabs);
    }

    fn apply_line_wrapping(&self, tab: &EditorTab) {
        tab.apply_wrap_geometry();
    }

    fn connect_mode_button(self: &Rc<Self>, button: &gtk::CheckButton, mode: ModeSelection) {
        let editor = Rc::clone(self);
        button.connect_toggled(move |button| {
            if !button.is_active() {
                return;
            }
            if let Some(tab) = editor.active_tab() {
                tab.document.borrow_mut().mode = mode;
                editor.apply_active_mode_profile(&tab);
                tab.render();
                let effective = tab.document.borrow().effective_mode();
                editor.mode_summary.set_label(mode_summary(effective));
                editor.sync_controls_from_active();
            }
        });
    }
}

fn mode_summary(effective: EditorMode) -> &'static str {
    match effective {
        EditorMode::Document => "Markdown",
        EditorMode::Code => "Code",
        EditorMode::Config => "Config",
        EditorMode::Dsl => "DSL",
    }
}

fn detected_format_name(path: Option<&Path>, source: &str, mode: EditorMode) -> &'static str {
    if mode == EditorMode::Document {
        return mode_summary(mode);
    }
    path.and_then(language_from_path)
        .or_else(|| detect_language(source))
        .map_or_else(|| mode_summary(mode), CodeLanguage::name)
}

fn icon_button(icon: &str, tooltip: &str) -> gtk::Button {
    gtk::Button::builder()
        .icon_name(icon)
        .tooltip_text(tooltip)
        .build()
}

fn unsaved_alert(
    parent: &gtk::ApplicationWindow,
    kicker: &str,
    title: &str,
    detail: &str,
    documents: &str,
    discard_label: &str,
    save_label: &str,
) -> UnsavedAlert {
    let window = gtk::Window::builder()
        .title(title)
        .transient_for(parent)
        .modal(true)
        .decorated(false)
        .resizable(false)
        .default_width(470)
        .build();
    window.add_css_class("outpost-alert-window");

    let surface = gtk::Box::new(gtk::Orientation::Vertical, 10);
    surface.add_css_class("outpost-alert-surface");
    let kicker = gtk::Label::new(Some(kicker));
    kicker.set_xalign(0.0);
    kicker.add_css_class("outpost-alert-kicker");
    surface.append(&kicker);
    let title = gtk::Label::new(Some(title));
    title.set_xalign(0.0);
    title.set_wrap(true);
    title.add_css_class("outpost-alert-title");
    surface.append(&title);
    let detail = gtk::Label::new(Some(detail));
    detail.set_xalign(0.0);
    detail.set_wrap(true);
    detail.set_max_width_chars(56);
    detail.add_css_class("outpost-alert-detail");
    surface.append(&detail);
    let documents = gtk::Label::new(Some(documents));
    documents.set_xalign(0.0);
    documents.set_wrap(true);
    documents.set_selectable(true);
    documents.add_css_class("outpost-alert-documents");
    surface.append(&documents);

    let actions = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    actions.set_halign(gtk::Align::End);
    actions.add_css_class("outpost-alert-actions");
    let back = gtk::Button::with_label("Back to Editor");
    back.add_css_class("outpost-alert-action");
    let discard = gtk::Button::with_label(discard_label);
    discard.add_css_class("outpost-alert-action");
    discard.add_css_class("destructive-action");
    let save = gtk::Button::with_label(save_label);
    save.add_css_class("outpost-alert-action");
    save.add_css_class("suggested-action");
    actions.append(&back);
    actions.append(&discard);
    actions.append(&save);
    surface.append(&actions);
    window.set_child(Some(&surface));
    window.set_default_widget(Some(&save));

    let close = gtk::EventControllerKey::new();
    let weak_window = window.downgrade();
    close.connect_key_pressed(move |_, key, _, _| {
        if key == gdk::Key::Escape {
            if let Some(window) = weak_window.upgrade() {
                window.close();
            }
            glib::Propagation::Stop
        } else {
            glib::Propagation::Proceed
        }
    });
    window.add_controller(close);

    UnsavedAlert {
        window,
        back,
        discard,
        save,
    }
}

fn connect_alert_dismissal(editor: &Rc<Editor>, window: &gtk::Window) {
    let editor = Rc::downgrade(editor);
    window.connect_close_request(move |_| {
        if let Some(editor) = editor.upgrade() {
            editor.unsaved_dialog_open.set(false);
            tab_focus(&editor);
        }
        glib::Propagation::Proceed
    });
}

fn tab_focus(editor: &Editor) {
    if let Some(tab) = editor.active_tab() {
        tab.view.grab_focus();
    }
}

fn menu_group(title: &str) -> gtk::Box {
    let group = gtk::Box::new(gtk::Orientation::Vertical, 2);
    group.set_hexpand(true);
    group.set_homogeneous(false);
    group.add_css_class("editor-command-shelf-group");
    let heading = gtk::Label::new(Some(title));
    heading.set_xalign(0.0);
    heading.add_css_class("editor-command-shelf-heading");
    group.append(&heading);
    group
}

fn shelf_separator() -> gtk::Separator {
    let separator = gtk::Separator::new(gtk::Orientation::Vertical);
    separator.add_css_class("editor-command-shelf-separator");
    separator
}

fn menu_action(label: &str, shortcut: &str) -> gtk::Button {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 18);
    let label = gtk::Label::new(Some(label));
    label.set_hexpand(true);
    label.set_xalign(0.0);
    let shortcut_label = gtk::Label::new(Some(shortcut));
    shortcut_label.add_css_class("dim-label");
    row.append(&label);
    row.append(&shortcut_label);

    let button = gtk::Button::new();
    button.set_has_frame(false);
    button.set_child(Some(&row));
    button.add_css_class("flat");
    button.add_css_class("editor-menu-action");
    button
}

fn setting_switch_row(label: &str, switch: &gtk::Switch) -> gtk::Box {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    row.add_css_class("editor-setting-row");
    let label = gtk::Label::new(Some(label));
    label.set_hexpand(true);
    label.set_xalign(0.0);
    switch.set_valign(gtk::Align::Center);
    row.append(&label);
    row.append(switch);
    row
}

fn install_tags(table: &gtk::TextTagTable) {
    let tags = [
        gtk::TextTag::builder().name("strong").weight(700).build(),
        gtk::TextTag::builder()
            .name("emphasis")
            .style(pango::Style::Italic)
            .build(),
        gtk::TextTag::builder()
            .name("strike")
            .strikethrough(true)
            .build(),
        gtk::TextTag::builder()
            .name("code")
            .family("monospace")
            .background("#20282a")
            .foreground("#f0c98e")
            .build(),
        gtk::TextTag::builder()
            .name("code-block")
            .family("monospace")
            .paragraph_background("#20292c")
            .foreground("#ddd7cf")
            .left_margin(56)
            .right_margin(56)
            .pixels_above_lines(7)
            .pixels_below_lines(7)
            .build(),
        gtk::TextTag::builder()
            .name("code-label")
            .family("monospace")
            .paragraph_background("#20292c")
            .foreground("#8eaaa8")
            .left_margin(56)
            .right_margin(56)
            .pixels_above_lines(5)
            .scale(0.72)
            .rise(2_000)
            .build(),
        gtk::TextTag::builder()
            .name("code-document")
            .family("monospace")
            .foreground("#ddd7cf")
            .build(),
        gtk::TextTag::builder()
            .name("syntax-keyword")
            .foreground("#e1aa62")
            .weight(650)
            .build(),
        gtk::TextTag::builder()
            .name("syntax-type")
            .foreground("#78b9c7")
            .build(),
        gtk::TextTag::builder()
            .name("syntax-string")
            .foreground("#9fbe7b")
            .build(),
        gtk::TextTag::builder()
            .name("syntax-comment")
            .foreground("#7f908d")
            .style(pango::Style::Italic)
            .build(),
        gtk::TextTag::builder()
            .name("syntax-number")
            .foreground("#c69bd6")
            .build(),
        gtk::TextTag::builder()
            .name("syntax-constant")
            .foreground("#d88d85")
            .build(),
        gtk::TextTag::builder()
            .name("syntax-function")
            .foreground("#d4c47c")
            .build(),
        gtk::TextTag::builder()
            .name("link")
            .underline(pango::Underline::Single)
            .foreground("#f7af47")
            .build(),
        gtk::TextTag::builder()
            .name("image")
            .foreground("#f7af47")
            .weight(700)
            .background("#20282a")
            .build(),
        gtk::TextTag::builder()
            .name("image-target")
            .family("monospace")
            .foreground("#8eaaa8")
            .scale(0.78)
            .rise(1_200)
            .build(),
        gtk::TextTag::builder()
            .name("heading1")
            .weight(700)
            .scale(1.8)
            .pixels_above_lines(16)
            .pixels_below_lines(8)
            .build(),
        gtk::TextTag::builder()
            .name("heading2")
            .weight(700)
            .scale(1.5)
            .pixels_above_lines(12)
            .pixels_below_lines(6)
            .build(),
        gtk::TextTag::builder()
            .name("heading")
            .weight(650)
            .scale(1.25)
            .pixels_above_lines(8)
            .build(),
        gtk::TextTag::builder()
            .name("quote")
            .foreground("#b9b2aa")
            .style(pango::Style::Italic)
            .left_margin(20)
            .build(),
        gtk::TextTag::builder()
            .name("list")
            .pixels_above_lines(2)
            .pixels_below_lines(2)
            .build(),
        gtk::TextTag::builder()
            .name("list-bullet-marker")
            .foreground_rgba(&gdk::RGBA::new(0.0, 0.0, 0.0, 0.0))
            .build(),
        gtk::TextTag::builder()
            .name("list-number-marker")
            .foreground("#f7af47")
            .weight(750)
            .scale(0.96)
            .build(),
        gtk::TextTag::builder()
            .name("list-task-marker")
            .foreground("#8fbe83")
            .weight(700)
            .build(),
        gtk::TextTag::builder()
            .name("table-header")
            .family("monospace")
            .paragraph_background("#20292c")
            .foreground("#f2ece4")
            .weight(700)
            .underline(pango::Underline::Single)
            .underline_rgba(&gdk::RGBA::parse("#53686a").expect("valid table rule color"))
            .pixels_above_lines(5)
            .pixels_below_lines(3)
            .build(),
        gtk::TextTag::builder()
            .name("table-delimiter")
            .family("monospace")
            .scale(0.01)
            .pixels_above_lines(0)
            .pixels_below_lines(0)
            .build(),
        gtk::TextTag::builder()
            .name("table-row")
            .family("monospace")
            .paragraph_background("#192123")
            .foreground("#ddd7cf")
            .pixels_above_lines(3)
            .pixels_below_lines(3)
            .build(),
        gtk::TextTag::builder()
            .name("table-source-hidden")
            .foreground_rgba(&gdk::RGBA::new(0.0, 0.0, 0.0, 0.0))
            .paragraph_background("#0a0f11")
            .build(),
        gtk::TextTag::builder()
            .name("thematic-break")
            .family("monospace")
            .foreground("#8eaaa8")
            .scale(0.82)
            .pixels_above_lines(6)
            .pixels_below_lines(6)
            .build(),
        gtk::TextTag::builder()
            .name("search")
            .background("#79551f")
            .foreground("#fffaf4")
            .build(),
        // GTK 4.16 can retain a stale visible-line byte index when an
        // `invisible` range is toggled and the rendered line is clicked. Keep
        // Markdown marker bytes in the Pango layout, but collapse and hide
        // them with the highest-priority tag so hit testing stays addressable.
        gtk::TextTag::builder()
            .name("hidden")
            .foreground_rgba(&gdk::RGBA::new(0.0, 0.0, 0.0, 0.0))
            .scale(0.01)
            .build(),
    ];
    for tag in tags {
        table.add(&tag);
    }
}

fn apply_span(buffer: &gtk::TextBuffer, span: &MarkdownSpan, source: &[char], tab_width: u8) {
    let name = match span.kind {
        SpanKind::Strong => "strong",
        SpanKind::Emphasis => "emphasis",
        SpanKind::Strikethrough => "strike",
        SpanKind::InlineCode => "code",
        SpanKind::CodeBlock => "code-block",
        SpanKind::CodeFenceLabel => "code-label",
        SpanKind::Link => "link",
        SpanKind::Image => "image",
        SpanKind::ImageTarget => "image-target",
        SpanKind::Heading(1) => "heading1",
        SpanKind::Heading(2) => "heading2",
        SpanKind::Heading(_) => "heading",
        SpanKind::BlockQuote => "quote",
        SpanKind::UnorderedList | SpanKind::OrderedList | SpanKind::TaskList => "list",
        SpanKind::TableHeader => "table-header",
        SpanKind::TableDelimiter => "table-delimiter",
        SpanKind::TableRow => "table-row",
        SpanKind::ThematicBreak => "thematic-break",
    };
    let range = if matches!(
        span.kind,
        SpanKind::UnorderedList | SpanKind::OrderedList | SpanKind::TaskList
    ) {
        span.full.clone()
    } else {
        span.content.clone()
    };
    apply_named(buffer, name, range.start, range.end);
    if let Some(marker) = span.list_marker() {
        apply_list_margin(
            buffer,
            list_line_start(source, marker.start),
            span.full.end,
            list_left_margin(source, marker.start, tab_width),
        );
        let marker_tag = match span.kind {
            SpanKind::UnorderedList => "list-bullet-marker",
            SpanKind::OrderedList => "list-number-marker",
            SpanKind::TaskList => "list-task-marker",
            _ => unreachable!("only list spans expose markers"),
        };
        apply_named(buffer, marker_tag, marker.start, marker.end);
    }
}

fn list_line_start(source: &[char], marker_start: usize) -> usize {
    let marker_start = marker_start.min(source.len());
    source[..marker_start]
        .iter()
        .rposition(|character| *character == '\n')
        .map_or(0, |index| index + 1)
}

fn list_left_margin(source: &[char], marker_start: usize, tab_width: u8) -> i32 {
    let marker_start = marker_start.min(source.len());
    let line_start = list_line_start(source, marker_start);
    let tab_width = usize::from(tab_width.clamp(1, 8));
    let columns = source[line_start..marker_start]
        .iter()
        .fold(0usize, |columns, character| match character {
            ' ' => columns.saturating_add(1),
            '\t' => columns.saturating_add(tab_width - columns % tab_width),
            _ => columns,
        });
    LIST_BASE_MARGIN_PX.saturating_add(
        i32::try_from(columns)
            .unwrap_or(i32::MAX)
            .saturating_mul(LIST_INDENT_COLUMN_PX),
    )
}

fn apply_list_margin(buffer: &gtk::TextBuffer, start: usize, end: usize, margin: i32) {
    let name = format!("list-margin-{margin}");
    let table = buffer.tag_table();
    if table.lookup(&name).is_none() {
        table.add(
            &gtk::TextTag::builder()
                .name(&name)
                .left_margin(margin)
                .build(),
        );
    }
    apply_named(buffer, &name, start, end);
}

fn syntax_tag_name(kind: SyntaxKind) -> &'static str {
    match kind {
        SyntaxKind::Keyword => "syntax-keyword",
        SyntaxKind::Type => "syntax-type",
        SyntaxKind::String => "syntax-string",
        SyntaxKind::Comment => "syntax-comment",
        SyntaxKind::Number => "syntax-number",
        SyntaxKind::Constant => "syntax-constant",
        SyntaxKind::Function => "syntax-function",
    }
}

fn apply_named(buffer: &gtk::TextBuffer, name: &str, start: usize, end: usize) {
    if start >= end {
        return;
    }
    let start = buffer.iter_at_offset(start.min(i32::MAX as usize) as i32);
    let end = buffer.iter_at_offset(end.min(i32::MAX as usize) as i32);
    buffer.apply_tag_by_name(name, &start, &end);
}

fn install_css() {
    let mut css = format!(
        ".editor-title-tab {{ min-height: 40px; margin: 0 3px; border: none; background: transparent; box-shadow: none; }}
         .editor-menu-button {{ min-width: 74px; min-height: 34px; margin: 0 4px; padding: 0 12px; border: none; border-radius: 0; background: transparent; color: {}; box-shadow: none; }}
         .editor-menu-button:hover, .editor-header-tab-group:hover {{ background: {}; }}
         .editor-menu-button:checked {{ color: {}; background: {}; box-shadow: none; }}
         popover.editor-menu-popover > contents {{ border-radius: 0; }}
         popover.editor-command-completion-popover > contents {{ border-radius: 0; }}
         .editor-menu {{ min-width: 240px; }}
         .editor-menu-section {{ margin: 6px 8px 3px; color: {}; font-size: 11px; font-weight: 700; }}
         .editor-menu-action, .editor-menu-action > button {{ min-height: 34px; padding: 0 8px; border: none; border-radius: 0; background: transparent; box-shadow: none; }}
         .editor-menu-action:hover, .editor-menu-action > button:hover {{ background: {}; }}
         .editor-setting-row {{ min-height: 34px; padding: 0 8px; }}
         .editor-new-tab {{ min-width: 24px; min-height: 30px; margin: 0 1px 0 0; padding: 0; border: none; border-radius: 0; background: transparent; color: {}; font-size: 16px; box-shadow: none; }}
         .editor-new-tab:hover {{ background: {}; color: {}; }}
         .editor-title-tab-strip {{ min-width: 0; }}
         .editor-tab-viewport {{ min-width: 0; }}
         .editor-header-tabs {{ margin-left: 0; margin-top: 4px; }}
         .editor-tab-overflow {{ min-width: 30px; min-height: 30px; padding: 0; border: none; border-radius: 0; background: transparent; box-shadow: none; }}
         .editor-tab-overflow:hover {{ background: {}; }}
         .editor-tab-overflow-list {{ min-width: 220px; padding: 6px; }}
         .editor-tab-overflow-list .editor-menu-action {{ min-width: 208px; }}
         .editor-menu-path {{ margin: 0 8px 6px; color: {}; font-size: 11px; }}
         .editor-header-tab-group {{ min-height: 36px; margin: 4px 2px 0 0; padding: 0 6px; color: {}; border: 1px solid transparent; border-bottom: none; border-radius: 7px 7px 0 0; background: transparent; box-shadow: none; }}
         .editor-header-tab-group:hover {{ background: {}; }}
         .editor-header-tab-group.active {{ color: {}; background: {}; border-color: {}; border-top-color: {}; box-shadow: none; outline-color: {}; }}
         .editor-tab-status-dot {{ min-width: 7px; min-height: 7px; border-radius: 999px; background: {}; }}
         .editor-header-tab {{ min-height: 34px; min-width: 80px; padding: 0 5px; border: none; border-radius: 0; background: transparent; color: inherit; box-shadow: none; }}
         .editor-header-tab-close {{ min-width: 22px; min-height: 34px; padding: 0; border: none; border-radius: 0; background: transparent; color: inherit; box-shadow: none; }}
         textview.editor-document, textview.editor-document text {{ background: {}; color: {}; font-family: Inter, Cantarell, sans-serif; font-size: 15px; }}
         .editor-format-toast {{ padding: 7px 13px; border: 1px solid {shelf_border}; border-radius: 999px; background: {shelf_surface}; box-shadow: 0 3px 12px rgba(0, 0, 0, 0.35); }}
         .editor-format-toast-label {{ color: {switch_knob}; font-size: 12px; font-weight: 600; }}
         .markdown-table {{ background: #181f21; border-top: 1px solid #53686a; border-left: 1px solid #53686a; }}
         .markdown-table-cell {{ min-width: 72px; padding: 3px 12px; color: #ddd7cf; background: #181f21; border-right: 1px solid #53686a; border-bottom: 1px solid #53686a; font-family: monospace; }}
         .markdown-table-header-cell {{ color: #f2ece4; background: #20292c; font-weight: 700; }}
         .editor-footer {{ min-height: 30px; padding: 0 12px; background: {}; color: {}; border-top: 1px solid {}; }}
         .editor-mode {{ min-width: 8px; color: {}; font-family: monospace; font-weight: 700; }}
         .editor-command-entry {{ margin-left: -2px; }}
         .editor-command-action {{ min-height: 28px; margin: 0 1px; padding: 0 8px; border: none; border-radius: 0; background: transparent; color: {}; box-shadow: none; }}
         .editor-command-action:hover {{ background: {}; color: {}; box-shadow: inset 0 -1px {}; text-shadow: 0 0 6px {}; }}
         .editor-command-completion {{ min-width: 240px; padding: 6px; }}
         .editor-command-completion-row {{ min-height: 28px; padding: 0 8px; border: none; border-radius: 0; background: transparent; box-shadow: none; }}
         .editor-status {{ font-size: 12px; }}
         .editor-command-shelf {{ min-height: 174px; background: {shelf_surface}; border-bottom: 1px solid {shelf_border}; font-size: 12px; }}
         .editor-command-shelf-groups {{ min-height: 142px; }}
         .editor-command-shelf-group {{ min-width: 170px; padding: 8px 26px 6px; }}
         .editor-command-shelf-heading {{ margin-bottom: 3px; color: {shelf_muted}; font-size: 9px; font-weight: 700; letter-spacing: 1.4px; }}
         .editor-command-shelf-separator {{ margin: 11px 0 8px; background: {shelf_border}; }}
         .editor-command-shelf .editor-menu-action {{ min-height: 23px; padding: 0 5px; border: none; border-radius: 4px; background: transparent; box-shadow: none; font-size: 12px; }}
         .editor-command-shelf .editor-menu-action:hover {{ background: {shelf_hover}; }}
         .editor-command-shelf .editor-menu-action .dim-label {{ color: {shelf_muted}; font-size: 10px; }}
         .editor-command-shelf .editor-setting-row {{ min-height: 28px; padding: 0 5px; }}
         .editor-command-shelf .editor-setting-row > label {{ margin-right: 10px; }}
         .editor-command-shelf .editor-mode-choice {{ min-height: 25px; margin-bottom: 1px; }}
         .editor-working-directory {{ min-height: 32px; padding: 0 26px; background: rgba(0, 0, 0, 0.08); border-top: 1px solid {shelf_border}; }}
         .editor-working-directory-icon {{ color: {shelf_muted}; -gtk-icon-size: 13px; }}
         .editor-working-directory-heading {{ margin-right: 8px; color: {shelf_muted}; font-size: 9px; font-weight: 700; letter-spacing: 0.4px; }}
         .editor-working-directory .editor-menu-path {{ margin: 0; color: {shelf_muted}; font-size: 11px; }}
         .editor-line-numbers {{ color: {shelf_muted}; background: rgba(255, 255, 255, 0.018); border-right: 1px solid {shelf_border}; }}
         .editor-shelf-choice, .editor-shelf-stepper {{ min-height: 24px; font-size: 11px; }}
         .editor-shelf-choice button {{ min-height: 24px; padding: 0 8px; border: 1px solid {shelf_border}; border-radius: 6px; background: rgba(255, 255, 255, 0.025); box-shadow: none; }}
         .editor-shelf-choice button:hover {{ border-color: {switch_on}; background: {shelf_hover}; }}
         spinbutton.editor-shelf-stepper {{ min-height: 24px; border: 1px solid {shelf_border}; border-radius: 6px; background: rgba(255, 255, 255, 0.025); box-shadow: none; }}
         spinbutton.editor-shelf-stepper text {{ min-width: 20px; min-height: 22px; padding: 0 4px; border: none; background: transparent; box-shadow: none; }}
         spinbutton.editor-shelf-stepper button {{ min-width: 22px; min-height: 22px; padding: 0; border: none; border-left: 1px solid {shelf_border}; border-radius: 0; background: transparent; box-shadow: none; }}
         spinbutton.editor-shelf-stepper button:hover {{ background: {shelf_hover}; }}
         .editor-command-shelf switch {{ min-width: 26px; min-height: 14px; padding: 1px; border: 1px solid transparent; border-radius: 999px; background: {switch_off}; box-shadow: none; }}
         .editor-command-shelf switch:checked {{ background: {switch_on}; }}
         .editor-command-shelf switch slider {{ min-width: 10px; min-height: 10px; margin: 0; border-radius: 999px; background: {switch_knob}; box-shadow: none; }}",
        outpost_tokens::TEXT_MUTED.css(),
        outpost_tokens::RAIL.css(),
        outpost_tokens::TEXT.css(),
        outpost_tokens::SURFACE.css(),
        outpost_tokens::TEXT_MUTED.css(),
        outpost_tokens::RAIL.css(),
        outpost_tokens::TEXT_MUTED.css(),
        outpost_tokens::RAIL.css(),
        outpost_tokens::TEXT.css(),
        outpost_tokens::RAIL.css(),
        outpost_tokens::TEXT_MUTED.css(),
        outpost_tokens::TEXT_MUTED.css(),
        outpost_tokens::RAIL.css(),
        outpost_tokens::TEXT.css(),
        outpost_tokens::SURFACE.css(),
        outpost_tokens::BORDER.css(),
        outpost_tokens::BORDER.css(),
        outpost_tokens::ACCENT.css(),
        outpost_tokens::ACCENT.css(),
        outpost_tokens::CANVAS.css(),
        outpost_tokens::TEXT.css(),
        outpost_tokens::SURFACE.css(),
        outpost_tokens::TEXT_MUTED.css(),
        outpost_tokens::BORDER.css(),
        outpost_tokens::ACCENT.css(),
        outpost_tokens::TEXT_MUTED.css(),
        outpost_tokens::RAIL.css(),
        outpost_tokens::TEXT.css(),
        outpost_tokens::ACCENT.css(),
        outpost_tokens::ACCENT.css(),
        shelf_surface = outpost_tokens::SURFACE.css(),
        shelf_border = outpost_tokens::BORDER.css(),
        shelf_muted = outpost_tokens::TEXT_MUTED.css(),
        shelf_hover = outpost_tokens::RAIL.css(),
        switch_off = outpost_tokens::BORDER.css(),
        switch_on = outpost_tokens::ACCENT_SUBTLE.css(),
        switch_knob = outpost_tokens::TEXT.css(),
    );
    css.push_str(&outpost_tokens::alert_stylesheet());
    let provider = gtk::CssProvider::new();
    provider.load_from_data(&css);
    gtk::style_context_add_provider_for_display(
        &gdk::Display::default().expect("display available"),
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );

    // The shared Outpost GTK stylesheet deliberately owns ordinary switch
    // geometry at user priority. Override only the editor's compact shelf
    // switches one level later so their size is not restored to 42x22.
    let compact_switches = gtk::CssProvider::new();
    compact_switches.load_from_data(
        ".editor-command-shelf switch { min-width: 26px; min-height: 14px; padding: 1px; border-width: 1px; }\n\
         .editor-command-shelf switch slider { min-width: 10px; min-height: 10px; padding: 0; margin: 0; border-width: 0; }",
    );
    gtk::style_context_add_provider_for_display(
        &gdk::Display::default().expect("display available"),
        &compact_switches,
        gtk::STYLE_PROVIDER_PRIORITY_USER + 1,
    );
}

#[cfg(test)]
mod titlebar_tests {
    use super::{
        DOCUMENT_SIDE_MARGIN_PX, LIST_BASE_MARGIN_PX, caret_scroll_margin,
        closing_last_tab_closes_editor, detected_format_name, forwarded_scroll_value,
        hard_wrap_for_mode, list_left_margin, list_line_start, profile_kind, quit_tab_plan,
        should_refuse_overwrite, uses_code_font, visible_titlebar_tabs,
    };
    use outpost_editor::document::EditorMode;
    use outpost_editor::settings::ProfileKind;
    use std::path::Path;

    #[test]
    fn excess_tabs_never_expand_the_titlebar() {
        assert_eq!(visible_titlebar_tabs(1024, 100), 5);
        assert_eq!(visible_titlebar_tabs(640, 100), 3);
    }

    #[test]
    fn titlebar_keeps_one_active_tab_at_narrow_widths() {
        assert_eq!(visible_titlebar_tabs(200, 20), 1);
        assert_eq!(visible_titlebar_tabs(1024, 0), 0);
    }

    #[test]
    fn closing_the_last_tab_closes_the_editor() {
        assert!(closing_last_tab_closes_editor(0));
        assert!(!closing_last_tab_closes_editor(1));
    }

    #[test]
    fn caret_margin_reserves_bottom_space_without_consuming_small_views() {
        assert_eq!(caret_scroll_margin(960), 0.05);
        assert_eq!(caret_scroll_margin(120), 0.25);
        assert_eq!(caret_scroll_margin(0), 0.0);
    }

    #[test]
    fn automatic_format_notice_prefers_specific_languages() {
        assert_eq!(
            detected_format_name(Some(Path::new("main.rs")), "fn main() {}", EditorMode::Code),
            "Rust"
        );
        assert_eq!(
            detected_format_name(
                Some(Path::new("settings.json")),
                "{\"enabled\": true}",
                EditorMode::Config,
            ),
            "JSON"
        );
        assert_eq!(
            detected_format_name(Some(Path::new("notes.md")), "# Notes", EditorMode::Document),
            "Markdown"
        );
    }

    #[test]
    fn rendered_lists_are_inset_from_the_document_margin() {
        assert_eq!(LIST_BASE_MARGIN_PX - DOCUMENT_SIDE_MARGIN_PX, 20);
    }

    #[test]
    fn nested_rendered_lists_add_source_indentation_to_the_base_inset() {
        let source = "- parent\n    - child\n\t- tab child\n"
            .chars()
            .collect::<Vec<_>>();

        assert_eq!(list_line_start(&source, 0), 0);
        assert_eq!(list_line_start(&source, 13), 9);
        assert_eq!(list_line_start(&source, 22), 21);
        assert_eq!(list_left_margin(&source, 0, 4), 68);
        assert_eq!(list_left_margin(&source, 13, 4), 92);
        assert_eq!(list_left_margin(&source, 22, 4), 92);
    }

    #[test]
    fn rendered_table_scroll_is_forwarded_and_bounded() {
        assert_eq!(
            forwarded_scroll_value(
                100.0,
                0.0,
                500.0,
                100.0,
                20.0,
                1.0,
                gtk::gdk::ScrollUnit::Wheel,
            ),
            120.0
        );
        assert_eq!(
            forwarded_scroll_value(
                390.0,
                0.0,
                500.0,
                100.0,
                20.0,
                1.0,
                gtk::gdk::ScrollUnit::Wheel,
            ),
            400.0
        );
        assert_eq!(
            forwarded_scroll_value(
                10.0,
                0.0,
                500.0,
                100.0,
                20.0,
                -1.0,
                gtk::gdk::ScrollUnit::Wheel,
            ),
            0.0
        );
        assert_eq!(
            forwarded_scroll_value(
                10.0,
                0.0,
                500.0,
                100.0,
                0.0,
                1.0,
                gtk::gdk::ScrollUnit::Wheel,
            ),
            42.0
        );
        assert_eq!(
            forwarded_scroll_value(
                100.0,
                0.0,
                500.0,
                100.0,
                20.0,
                3.5,
                gtk::gdk::ScrollUnit::Surface,
            ),
            103.5
        );
    }

    #[test]
    fn force_modifier_is_required_to_overwrite_a_different_existing_path() {
        assert!(should_refuse_overwrite(true, true, false, false));
        assert!(!should_refuse_overwrite(true, true, false, true));
        assert!(!should_refuse_overwrite(true, true, true, false));
        assert!(!should_refuse_overwrite(true, false, false, false));
    }

    #[test]
    fn quit_closes_clean_tabs_and_retains_modified_tabs() {
        let (clean, modified) = quit_tab_plan(&[false, true, false, true]);

        assert_eq!(clean, vec![0, 2]);
        assert_eq!(modified, vec![1, 3]);
    }

    #[test]
    fn code_like_documents_keep_one_font_across_interaction_modes() {
        assert!(!uses_code_font(EditorMode::Document));
        assert!(uses_code_font(EditorMode::Code));
        assert!(uses_code_font(EditorMode::Config));
        assert!(uses_code_font(EditorMode::Dsl));
    }

    #[test]
    fn every_effective_mode_selects_its_own_persisted_profile() {
        assert_eq!(profile_kind(EditorMode::Document), ProfileKind::Document);
        assert_eq!(profile_kind(EditorMode::Code), ProfileKind::Code);
        assert_eq!(profile_kind(EditorMode::Config), ProfileKind::Config);
        assert_eq!(profile_kind(EditorMode::Dsl), ProfileKind::Dsl);
    }

    #[test]
    fn hard_wrapping_uses_words_for_documents_and_characters_for_code() {
        assert_eq!(
            hard_wrap_for_mode("one two", 4, EditorMode::Document),
            "one\ntwo"
        );
        assert_eq!(
            hard_wrap_for_mode("one two", 4, EditorMode::Code),
            "one \ntwo"
        );
        assert_eq!(
            hard_wrap_for_mode("one two", 4, EditorMode::Config),
            "one \ntwo"
        );
        assert_eq!(
            hard_wrap_for_mode("one two", 4, EditorMode::Dsl),
            "one \ntwo"
        );
    }
}
