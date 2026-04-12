use std::time::Duration;

use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Rect},
    style::{Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Paragraph, Widget, Wrap},
    Frame,
};
use ratzilla::event::KeyCode;

use crate::{
    site::{
        components::hero_banners::{banner_lines, BANNER_MAX_INDEX},
        inspector::{self, InspectorHeader},
        spacing::{InspectSpacing, Spacing, SpacingField, SpacingFieldSpec},
    },
    ui::{chrome::colors, input::ElementId},
};

const HERO_FIELDS: &[SpacingFieldSpec] = &[
    SpacingFieldSpec::new(SpacingField::MarginBottom, "layout", 0, 1),
    SpacingFieldSpec::new(SpacingField::MarginLeft, "align_x", 0, 2),
    SpacingFieldSpec::new(SpacingField::MarginTop, "align_y", 0, 2),
    SpacingFieldSpec::new(SpacingField::PaddingLeft, "offset_x", 0, 24),
    SpacingFieldSpec::new(SpacingField::PaddingTop, "offset_y", 0, 12),
    SpacingFieldSpec::new(SpacingField::Width, "banner", 0, BANNER_MAX_INDEX),
    SpacingFieldSpec::new(SpacingField::Height, "reveal", 0, 5),
    SpacingFieldSpec::new(SpacingField::GapX, "copy", 0, 3),
    SpacingFieldSpec::new(SpacingField::GapY, "right", 0, 6),
    SpacingFieldSpec::new(SpacingField::MaxWidth, "split", 34, 72),
];

const DEFAULT_SPACING: Spacing = Spacing {
    margin: crate::site::spacing::Edges {
        top: 1,
        right: 0,
        bottom: 0,
        left: 0,
    },
    padding: crate::site::spacing::Edges {
        top: 1,
        right: 0,
        bottom: 0,
        left: 2,
    },
    gap: crate::site::spacing::Gap { x: 0, y: 1 },
    size: crate::site::spacing::SizeHints {
        width: 0,
        height: 3,
        min_width: 0,
        min_height: 0,
        max_width: 58,
        max_height: 0,
    },
};

#[derive(Debug, Clone)]
pub struct HeroLanding {
    spacing: Spacing,
    reveal_started_at: Duration,
    restart_reveal_on_next_render: bool,
}

impl HeroLanding {
    pub fn new() -> Self {
        Self {
            spacing: DEFAULT_SPACING,
            reveal_started_at: Duration::ZERO,
            restart_reveal_on_next_render: false,
        }
    }

    pub fn with_preset(preset: Option<&str>) -> Self {
        let mut hero = Self::new();
        hero.apply_preset(preset.unwrap_or("default"));
        hero
    }

    pub fn apply_preset(&mut self, preset: &str) {
        self.spacing = DEFAULT_SPACING;
        match preset {
            "block-noise" | "noise" => {
                self.spacing.size.width = 1;
                self.spacing.size.height = 1;
                self.spacing.gap.x = 1;
                self.spacing.gap.y = 1;
            }
            "figlet" | "figlet-ascii" => {
                self.spacing.size.width = 1;
                self.spacing.gap.x = 1;
                self.spacing.gap.y = 1;
            }
            "ripple-terminal" | "ripple" => {
                self.spacing.size.width = 2;
                self.spacing.size.height = 2;
                self.spacing.gap.x = 2;
                self.spacing.gap.y = 0;
                self.spacing.size.max_width = 54;
            }
            "minimal-ascii" | "ascii" => {
                self.spacing.size.width = 2;
                self.spacing.gap.x = 2;
                self.spacing.gap.y = 0;
                self.spacing.size.max_width = 54;
            }
            "fast-evals" | "evals" => {
                self.spacing.size.width = 3;
                self.spacing.size.height = 3;
                self.spacing.gap.x = 1;
                self.spacing.gap.y = 2;
                self.spacing.margin.left = 1;
            }
            "plasma" | "plasma-wire" => {
                self.spacing.size.width = 0;
                self.spacing.size.height = 4;
                self.spacing.gap.x = 1;
                self.spacing.gap.y = 4;
            }
            "raster-wipe" | "raster" => {
                self.spacing.size.width = 4;
                self.spacing.size.height = 5;
                self.spacing.gap.x = 2;
                self.spacing.gap.y = 4;
            }
            "starfield" | "stars" => {
                self.spacing.size.width = 2;
                self.spacing.size.height = 2;
                self.spacing.gap.x = 2;
                self.spacing.gap.y = 5;
            }
            "scroller" | "demo-scroller" => {
                self.spacing.size.width = 3;
                self.spacing.size.height = 5;
                self.spacing.gap.x = 3;
                self.spacing.gap.y = 6;
            }
            "quiet-proof" | "proof" | "unicode-block" => {
                self.spacing.size.width = 0;
                self.spacing.size.height = 0;
                self.spacing.gap.x = 3;
                self.spacing.gap.y = 1;
            }
            "box-drawing" | "box" => {
                self.spacing.size.width = 3;
                self.spacing.gap.x = 0;
                self.spacing.gap.y = 3;
                self.spacing.size.max_width = 52;
            }
            "shaded" | "ansi-shaded" => {
                self.spacing.size.width = 4;
                self.spacing.gap.x = 1;
                self.spacing.gap.y = 1;
            }
            "shaded-noise" => {
                self.spacing.size.width = 4;
                self.spacing.size.height = 1;
                self.spacing.gap.x = 1;
                self.spacing.gap.y = 1;
            }
            "braille" | "dot" => {
                self.spacing.size.width = 5;
                self.spacing.gap.x = 2;
                self.spacing.gap.y = 0;
            }
            "pipeline" | "flow" => {
                self.spacing.margin.bottom = 1;
                self.spacing.size.width = 0;
                self.spacing.size.height = 3;
                self.spacing.gap.x = 0;
                self.spacing.gap.y = 0;
            }
            "open-right" | "open" => {
                self.spacing.size.width = 2;
                self.spacing.gap.x = 0;
                self.spacing.gap.y = 3;
            }
            _ => {}
        }
    }

    pub fn inspect_id(&self) -> ElementId {
        ElementId::SECTION_HERO
    }

    pub fn property_count(&self) -> usize {
        self.spacing_property_count()
    }

    pub fn handle_inspector_key(&mut self, key: KeyCode, selected_property: usize) {
        let before = self.spacing;
        inspector::handle_spacing_key(self, key, selected_property);
        if self.spacing != before
            && self.inspector_field(selected_property) == Some(SpacingField::Height)
        {
            self.restart_reveal_on_next_render = true;
        }
    }

    pub fn render_inspector(&self, frame: &mut Frame, area: Rect, selected_property: usize) {
        inspector::render_spacing_inspector(
            frame,
            area,
            InspectorHeader {
                id: self.inspect_id(),
                element: "Hero landing",
                relation_label: Some(("contains", "banner + copy + right rail")),
            },
            self,
            selected_property,
        );
    }

    pub fn render(&mut self, buffer: &mut Buffer, area: Rect, elapsed: Duration) {
        if self.restart_reveal_on_next_render {
            self.reveal_started_at = elapsed;
            self.restart_reveal_on_next_render = false;
        }
        self.render_at(buffer, area, self.reveal_elapsed(elapsed), elapsed);
    }

    pub fn render_snapshot(&self, buffer: &mut Buffer, area: Rect, elapsed: Duration) {
        self.render_at(buffer, area, elapsed, elapsed);
    }

    fn render_at(
        &self,
        buffer: &mut Buffer,
        area: Rect,
        reveal_elapsed: Duration,
        elapsed: Duration,
    ) {
        if area.width < 32 || area.height < 12 {
            return;
        }

        let content = self.content_rect(area);

        match self.spacing.margin.bottom {
            1 => self.render_pipeline_layout(buffer, content, reveal_elapsed, elapsed),
            _ => self.render_side_by_side(buffer, content, reveal_elapsed, elapsed),
        }
    }

    fn render_side_by_side(
        &self,
        buffer: &mut Buffer,
        content: Rect,
        reveal_elapsed: Duration,
        elapsed: Duration,
    ) {
        let split = self.spacing.size.max_width.min(content.width);
        let left_width = split.min(content.width.saturating_sub(24)).max(28);
        let right_width = content.width.saturating_sub(left_width.saturating_add(4));
        let left = Rect::new(content.x, content.y, left_width, content.height);
        let right = Rect::new(
            content.x.saturating_add(left_width).saturating_add(4),
            content.y.saturating_add(1),
            right_width,
            content.height.saturating_sub(2),
        );

        self.render_banner(buffer, left, reveal_elapsed);
        self.render_copy(buffer, left);
        if right.width >= 22 {
            self.render_right(buffer, right, elapsed);
        }
    }

    fn reveal_elapsed(&self, elapsed: Duration) -> Duration {
        elapsed
            .checked_sub(self.reveal_started_at)
            .unwrap_or(Duration::ZERO)
    }

    fn inspector_field(&self, selected_property: usize) -> Option<SpacingField> {
        self.spacing_fields()
            .get(selected_property)
            .map(|spec| spec.field)
    }

    fn content_rect(&self, area: Rect) -> Rect {
        let width = area.width.saturating_sub(10).min(118).max(24);
        let height = area.height.saturating_sub(4).min(30).max(10);
        let x = match self.spacing.margin.left {
            0 => area.x.saturating_add(4),
            1 => area.x.saturating_add(area.width.saturating_sub(width) / 2),
            _ => area
                .x
                .saturating_add(area.width.saturating_sub(width).saturating_sub(4)),
        }
        .saturating_add(self.spacing.padding.left);
        let y = match self.spacing.margin.top {
            0 => area.y.saturating_add(2),
            1 => area
                .y
                .saturating_add(area.height.saturating_sub(height) / 2),
            _ => area
                .y
                .saturating_add(area.height.saturating_sub(height).saturating_sub(2)),
        }
        .saturating_add(self.spacing.padding.top);

        Rect::new(
            x.min(area.x.saturating_add(area.width.saturating_sub(1))),
            y.min(area.y.saturating_add(area.height.saturating_sub(1))),
            width.min(area.right().saturating_sub(x)),
            height.min(area.bottom().saturating_sub(y)),
        )
    }

    fn render_banner(&self, buffer: &mut Buffer, area: Rect, elapsed: Duration) {
        let lines = banner_lines(self.spacing.size.width);
        for (row, line) in lines.iter().enumerate() {
            if row as u16 >= area.height {
                break;
            }
            let text = reveal_line(line, row, self.spacing.size.height, elapsed);
            Paragraph::new(Line::from(Span::styled(
                text,
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD),
            )))
            .render(
                Rect::new(area.x, area.y.saturating_add(row as u16), area.width, 1),
                buffer,
            );
        }
    }

    fn render_copy(&self, buffer: &mut Buffer, area: Rect) {
        let y = area
            .y
            .saturating_add(banner_lines(self.spacing.size.width).len() as u16)
            .saturating_add(2);
        if y >= area.bottom() {
            return;
        }

        let copy = copy_lines(self.spacing.gap.x);
        let mut lines = Vec::with_capacity(copy.1.len() + 2);
        lines.push(Line::from(Span::styled(
            copy.0,
            Style::default()
                .fg(colors::ACCENT)
                .add_modifier(Modifier::BOLD),
        )));
        lines.push(Line::raw(""));
        for line in copy.1 {
            lines.push(Line::from(Span::styled(
                *line,
                Style::default().fg(colors::TEXT),
            )));
        }

        Paragraph::new(Text::from(lines))
            .wrap(Wrap { trim: true })
            .render(Rect::new(area.x, y, area.width, area.bottom() - y), buffer);
    }

    fn render_pipeline_layout(
        &self,
        buffer: &mut Buffer,
        content: Rect,
        reveal_elapsed: Duration,
        _elapsed: Duration,
    ) {
        let lines = banner_lines(self.spacing.size.width);
        let banner_w = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as u16;
        let banner_h = lines.len() as u16;

        let banner_x = content
            .x
            .saturating_add(content.width.saturating_sub(banner_w) / 2);
        let banner_rect = Rect::new(
            banner_x,
            content.y,
            banner_w.min(content.width),
            banner_h.min(content.height),
        );

        self.render_banner(buffer, banner_rect, reveal_elapsed);

        let copy_y = content.y.saturating_add(banner_h).saturating_add(2);
        if copy_y >= content.bottom() {
            return;
        }

        let copy = copy_lines(self.spacing.gap.x);
        let mut copy_lines_vec = Vec::new();
        copy_lines_vec.push(
            Line::from(Span::styled(
                copy.0,
                Style::default()
                    .fg(colors::ACCENT)
                    .add_modifier(Modifier::BOLD),
            ))
            .alignment(Alignment::Center),
        );
        copy_lines_vec.push(Line::raw(""));
        for line in copy.1 {
            copy_lines_vec.push(
                Line::from(Span::styled(*line, Style::default().fg(colors::TEXT)))
                    .alignment(Alignment::Center),
            );
        }

        Paragraph::new(Text::from(copy_lines_vec))
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: true })
            .render(
                Rect::new(
                    content.x,
                    copy_y,
                    content.width,
                    content.bottom().saturating_sub(copy_y).saturating_sub(6),
                ),
                buffer,
            );

        let is_wide = content.width >= 74;
        let pipeline_h = if is_wide { 2 } else { 5 };
        let copy_h = if is_wide { 8 } else { 11 };
        let pipeline_y = copy_y
            .saturating_add(copy_h)
            .min(content.bottom().saturating_sub(pipeline_h));

        if pipeline_y <= copy_y {
            return;
        }

        let pipeline_text = if is_wide {
            vec![
                Line::from(vec![
                    Span::styled("[ SOURCE CODE ]", Style::default().fg(colors::MUTED)),
                    Span::styled("  =====>  ", Style::default().fg(colors::ACCENT)),
                    Span::styled("[ PLOKE PARSER ]", Style::default().fg(colors::MUTED)),
                    Span::styled("  =====>  ", Style::default().fg(colors::ACCENT)),
                    Span::styled("[ SYMBOL GRAPH ]", Style::default().fg(colors::MUTED)),
                ])
                .alignment(Alignment::Center),
                Line::from(vec![
                    Span::styled("  (raw text)   ", Style::default().fg(colors::TEXT)),
                    Span::styled("          ", Style::default().fg(colors::TEXT)),
                    Span::styled("  (native Rust) ", Style::default().fg(colors::TEXT)),
                    Span::styled("          ", Style::default().fg(colors::TEXT)),
                    Span::styled("(queryable context)", Style::default().fg(colors::TEXT)),
                ])
                .alignment(Alignment::Center),
            ]
        } else {
            vec![
                Line::from(Span::styled(
                    "[ SOURCE CODE ]",
                    Style::default().fg(colors::MUTED),
                ))
                .alignment(Alignment::Center),
                Line::from(Span::styled("  v  ", Style::default().fg(colors::ACCENT)))
                    .alignment(Alignment::Center),
                Line::from(Span::styled(
                    "[ PLOKE PARSER ]",
                    Style::default().fg(colors::MUTED),
                ))
                .alignment(Alignment::Center),
                Line::from(Span::styled("  v  ", Style::default().fg(colors::ACCENT)))
                    .alignment(Alignment::Center),
                Line::from(Span::styled(
                    "[ SYMBOL GRAPH ]",
                    Style::default().fg(colors::MUTED),
                ))
                .alignment(Alignment::Center),
            ]
        };

        Paragraph::new(Text::from(pipeline_text))
            .alignment(Alignment::Center)
            .render(
                Rect::new(content.x, pipeline_y, content.width, pipeline_h),
                buffer,
            );
    }

    fn render_right(&self, buffer: &mut Buffer, area: Rect, elapsed: Duration) {
        match self.spacing.gap.y {
            0 => render_terminal_mock(buffer, area, elapsed),
            1 => render_proof_rail(buffer, area),
            2 => render_eval_stats(buffer, area),
            3 => render_blank_prompt(buffer, area),
            4 => render_wireframe_graph(buffer, area, elapsed),
            5 => render_starfield(buffer, area, elapsed),
            _ => render_scroller(buffer, area, elapsed),
        }
    }
}

impl Default for HeroLanding {
    fn default() -> Self {
        Self::new()
    }
}

impl InspectSpacing for HeroLanding {
    fn spacing(&self) -> &Spacing {
        &self.spacing
    }

    fn spacing_mut(&mut self) -> &mut Spacing {
        &mut self.spacing
    }

    fn spacing_defaults(&self) -> Spacing {
        DEFAULT_SPACING
    }

    fn spacing_fields(&self) -> &'static [SpacingFieldSpec] {
        HERO_FIELDS
    }
}

fn copy_lines(index: u16) -> (&'static str, &'static [&'static str]) {
    match index {
        1 => (
            "Graph context for serious code work.",
            &[
                "Ploke parses the repository first, then gives the model the symbols, edges, and local proof it needs.",
                "The result should feel less like file stuffing and more like a terminal pair who can cite the codebase.",
            ],
        ),
        2 => (
            "A code graph the model can actually use.",
            &[
                "Ask about behavior, trace the owning symbols, inspect the evidence, and keep the answer tied to source structure.",
                "Ploke is being built for Rust projects where context quality matters more than chat-window volume.",
            ],
        ),
        3 => (
            "Terminal-native context, not dashboard theater.",
            &[
                "Ploke keeps the interface close to the work: parse, retrieve, answer, verify.",
                "The landing page should make that discipline visible without pretending the product is a generic analytics app.",
            ],
        ),
        _ => (
            "Ploke turns a Rust codebase into model-ready structure.",
            &[
                "It builds graph context from real syntax so assistant answers can follow definitions, call paths, and evidence instead of guessing from loose snippets.",
                "",
                "> ploke start --sync-workspace",
            ],
        ),
    }
}

fn reveal_line(source: &str, row: usize, mode: u16, elapsed: Duration) -> String {
    match mode {
        1 => noise_reveal(source, row, elapsed, 28, 34),
        2 => ripple_reveal(source, row, elapsed, 22, 5),
        3 => noise_reveal(source, row, elapsed, 12, 20),
        4 => plasma_reveal(source, row, elapsed),
        5 => raster_wipe_reveal(source, row, elapsed),
        _ => source.to_owned(),
    }
}

fn noise_reveal(
    source: &str,
    row: usize,
    elapsed: Duration,
    delay_ms: u64,
    speed_ms: u64,
) -> String {
    let elapsed = elapsed.as_millis() as u64;
    source
        .chars()
        .enumerate()
        .map(|(col, ch)| {
            if ch == ' ' {
                return ' ';
            }
            let threshold = row as u64 * delay_ms + col as u64 * speed_ms;
            if elapsed >= threshold {
                ch
            } else {
                noise_char(row, col, elapsed)
            }
        })
        .collect()
}

fn ripple_reveal(source: &str, row: usize, elapsed: Duration, speed_ms: u64, slope: u64) -> String {
    let elapsed = elapsed.as_millis() as u64;
    source
        .chars()
        .enumerate()
        .map(|(col, ch)| {
            if ch == ' ' {
                return ' ';
            }
            let distance = col as u64 + row as u64 * slope;
            if elapsed >= distance * speed_ms {
                ch
            } else {
                '.'
            }
        })
        .collect()
}

fn noise_char(row: usize, col: usize, elapsed: u64) -> char {
    const NOISE: &[u8] = b".:+#";
    let index = (row as u64 * 17 + col as u64 * 31 + elapsed / 80) as usize % NOISE.len();
    NOISE[index] as char
}

fn plasma_reveal(source: &str, row: usize, elapsed: Duration) -> String {
    let elapsed = elapsed.as_millis() as u64;
    source
        .chars()
        .enumerate()
        .map(|(col, ch)| {
            if ch == ' ' {
                return ' ';
            }
            let threshold = row as u64 * 80 + col as u64 * 18;
            if elapsed >= threshold.saturating_add(560) {
                ch
            } else {
                plasma_char(row, col, elapsed)
            }
        })
        .collect()
}

fn raster_wipe_reveal(source: &str, row: usize, elapsed: Duration) -> String {
    let elapsed = elapsed.as_millis() as u64;
    let wipe = elapsed.saturating_sub(row as u64 * 70) / 24;
    source
        .chars()
        .enumerate()
        .map(|(col, ch)| {
            if ch == ' ' {
                return ' ';
            }
            if col as u64 <= wipe {
                ch
            } else if col as u64 <= wipe.saturating_add(4) {
                '='
            } else {
                '-'
            }
        })
        .collect()
}

fn plasma_char(row: usize, col: usize, elapsed: u64) -> char {
    const PLASMA: &[u8] = b".:-=+*#";
    let phase = elapsed / 70;
    let wave_a = ((col as u64 + phase) % 9).abs_diff(4);
    let wave_b = ((row as u64 * 2 + col as u64 / 2 + phase) % 7).abs_diff(3);
    let index = ((wave_a + wave_b) as usize).min(PLASMA.len().saturating_sub(1));
    PLASMA[index] as char
}

fn render_terminal_mock(buffer: &mut Buffer, area: Rect, elapsed: Duration) {
    let step = ((elapsed.as_millis() / 450) as usize).min(5);
    let rows = [
        "$ ploke ask \"where is retry policy set?\"",
        "parse  crates: 18  symbols: 42,719",
        "trace  RetryLayer -> transport::client",
        "cite   src/net/client.rs:118",
        "answer config flows through ClientBuilder",
        "verify 3 linked symbols, 0 stale edges",
    ];
    render_right_lines(buffer, area, " live terminal sketch ", &rows[..=step]);
}

fn render_proof_rail(buffer: &mut Buffer, area: Rect) {
    let rows = [
        "Parser      :: native-rs (locked)",
        "Retrieval   :: symbol-graph",
        "Source      :: verified",
        "UI tests    :: passing (142 ms)",
        "Connection  :: stable",
    ];
    render_right_lines(buffer, area, "[ SYNC STATUS ]", &rows);
}

fn render_eval_stats(buffer: &mut Buffer, area: Rect) {
    let title = "[ GRAPH METRICS ]";
    let rows = [
        "Crates Parsed   18",
        "Symbols Bound   42,719",
        "Edges Traced    112,054",
        "Cache Hit Rate  98.4%",
        "Memory Usage    124 MB",
    ];
    let mut lines = Vec::with_capacity(rows.len() + 2);
    lines.push(Line::from(vec![
        Span::styled("│ ", Style::default().fg(colors::MUTED)),
        Span::styled(title, Style::default().fg(colors::MUTED)),
    ]));
    lines.push(Line::from(Span::styled(
        "│",
        Style::default().fg(colors::MUTED),
    )));
    for row in rows {
        lines.push(Line::from(vec![
            Span::styled("│ ", Style::default().fg(colors::MUTED)),
            Span::styled(row, Style::default().fg(colors::TEXT)),
        ]));
    }

    Paragraph::new(Text::from(lines))
        .alignment(Alignment::Left)
        .wrap(Wrap { trim: false })
        .render(area, buffer);
}

fn render_blank_prompt(buffer: &mut Buffer, area: Rect) {
    let mut lines = Vec::with_capacity(5);
    lines.push(Line::from(Span::styled(
        "--- RUNTIME ---",
        Style::default().fg(colors::MUTED),
    )));
    lines.push(Line::raw(""));
    lines.push(Line::from(vec![
        Span::styled("> ", Style::default().fg(colors::ACCENT)),
        Span::styled(
            "ploke trace --owner AppState",
            Style::default().fg(colors::TEXT),
        ),
    ]));
    lines.push(Line::from(Span::styled(
        "Tracing symbol ownership...",
        Style::default().fg(colors::MUTED),
    )));
    lines.push(Line::from(Span::styled(
        "Found 3 linked symbols.",
        Style::default().fg(colors::TEXT),
    )));

    Paragraph::new(Text::from(lines))
        .alignment(Alignment::Left)
        .wrap(Wrap { trim: false })
        .render(area, buffer);
}

fn render_wireframe_graph(buffer: &mut Buffer, area: Rect, elapsed: Duration) {
    let phase = (elapsed.as_millis() / 220) as usize;
    let rows = [
        "wire graph",
        "       parse_crate()",
        "          /  \\",
        "   items() -- edges()",
        "      \\       /",
        "   evidence_span()",
        "   symbols locked",
    ];
    render_right_art(buffer, area, " wireframe graph ", &rows, phase);
}

fn render_starfield(buffer: &mut Buffer, area: Rect, elapsed: Duration) {
    let phase = (elapsed.as_millis() / 110) as usize;
    let rows = [
        "context field",
        ".     *     .       +",
        "   +      .    *",
        "*    symbol trace    .",
        "   .     -> edge ->",
        "+      evidence      *",
        "   .        +      .",
    ];
    render_right_art(buffer, area, " starfield trace ", &rows, phase);
}

fn render_scroller(buffer: &mut Buffer, area: Rect, elapsed: Duration) {
    let offset = ((elapsed.as_millis() / 160) as usize) % 24;
    let row = format!(
        "{}{}",
        " ".repeat(offset.min(23)),
        "parse -> graph -> retrieve -> cite -> verify"
    );
    let rows = [
        "bottom scroller",
        "live route",
        row.as_str(),
        "symbols stay tied",
        "to source evidence",
    ];
    render_right_lines(buffer, area, " scroller ", &rows);
}

fn render_right_art(
    buffer: &mut Buffer,
    area: Rect,
    title: &'static str,
    rows: &[&'static str],
    phase: usize,
) {
    let mut lines = Vec::with_capacity(rows.len() + 2);
    lines.push(Line::from(Span::styled(
        title,
        Style::default().fg(colors::MUTED),
    )));
    lines.push(Line::raw(""));
    for (index, row) in rows.iter().enumerate() {
        let color = if (index + phase) % 3 == 0 {
            colors::ACCENT
        } else {
            colors::TEXT
        };
        lines.push(Line::from(Span::styled(*row, Style::default().fg(color))));
    }

    Paragraph::new(Text::from(lines))
        .alignment(Alignment::Left)
        .wrap(Wrap { trim: false })
        .render(area, buffer);
}

fn render_right_lines(buffer: &mut Buffer, area: Rect, title: &str, rows: &[&str]) {
    let mut lines = Vec::with_capacity(rows.len() + 2);
    lines.push(Line::from(Span::styled(
        title,
        Style::default().fg(colors::MUTED),
    )));
    lines.push(Line::raw(""));
    for row in rows {
        lines.push(Line::from(Span::styled(
            *row,
            Style::default().fg(colors::TEXT),
        )));
    }

    Paragraph::new(Text::from(lines))
        .alignment(Alignment::Left)
        .wrap(Wrap { trim: false })
        .render(area, buffer);
}
