use std::{io, time::Duration};

use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
    Frame,
};
use serde::Deserialize;

use crate::ui::{
    chrome::{colors, nav_chip, outer_shell_block, panel_block},
    contracts::{Pane, Prototype, RenderContext, TimedPane},
};

const HERO_JSON: &str = include_str!("../../../data/evals/derived/hero.json");
const RULE_A: u8 = 90;
const RULE_B: u8 = 150;

pub struct HeroCellularAutomataV1 {
    hero: HeroSnapshot,
    header: HeaderPane,
    left_rail: LeftRailPane,
    center_stage: CenterStagePane,
    right_rail: RightRailPane,
    footer: FooterPane,
}

impl HeroCellularAutomataV1 {
    pub fn new() -> Self {
        Self {
            hero: serde_json::from_str(HERO_JSON).expect("valid hero eval snapshot"),
            header: HeaderPane,
            left_rail: LeftRailPane,
            center_stage: CenterStagePane,
            right_rail: RightRailPane,
            footer: FooterPane,
        }
    }
}

impl Prototype for HeroCellularAutomataV1 {
    fn name(&self) -> &'static str {
        "hero_cellular_automata_v1"
    }

    fn render(&self, frame: &mut Frame, elapsed: Duration) {
        let viewport = frame.area();
        frame.render_widget(
            Block::new().style(Style::default().bg(colors::BG)),
            viewport,
        );

        let outer = outer_shell_block();
        let inner = outer.inner(viewport);
        frame.render_widget(outer, viewport);

        let layout = PageLayout::new(inner);
        let body = BodyLayout::new(layout.body);
        let ctx = RenderContext {
            data: &self.hero,
            elapsed,
        };

        self.header
            .render_timed(frame, layout.header, &ctx, elapsed);
        render_automata_background(frame, layout.body, elapsed);
        self.left_rail
            .render_timed(frame, body.left_rail, &ctx, elapsed);
        self.center_stage
            .render_timed(frame, body.center_stage, &ctx, elapsed);
        self.right_rail
            .render_timed(frame, body.right_rail, &ctx, elapsed);
        self.footer
            .render_timed(frame, layout.footer, &ctx, elapsed);
    }

    fn render_pane(
        &self,
        frame: &mut Frame,
        full_viewport: Rect,
        pane_id: &str,
        elapsed: Duration,
    ) -> io::Result<()> {
        let area = frame.area();
        frame.render_widget(Clear, area);

        let layout = PageLayout::new(outer_shell_block().inner(full_viewport));
        let ctx = RenderContext {
            data: &self.hero,
            elapsed,
        };

        match pane_id {
            "header" => self.header.render_timed(frame, area, &ctx, elapsed),
            "automata-field" => render_automata_background(frame, area, elapsed),
            "left-rail" => self.left_rail.render_timed(frame, area, &ctx, elapsed),
            "center-stage" => self.center_stage.render_timed(frame, area, &ctx, elapsed),
            "right-rail" => self.right_rail.render_timed(frame, area, &ctx, elapsed),
            "footer" => self.footer.render_timed(frame, area, &ctx, elapsed),
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!(
                        "unknown pane id: {pane_id}; known panes: {}",
                        layout.known_panes()
                    ),
                ))
            }
        }

        Ok(())
    }

    fn pane_rect(&self, full_viewport: Rect, pane_id: &str) -> Option<Rect> {
        let layout = PageLayout::new(outer_shell_block().inner(full_viewport));
        let body = BodyLayout::new(layout.body);
        match pane_id {
            "automata-field" => Some(layout.body),
            "left-rail" => Some(body.left_rail),
            "center-stage" => Some(body.center_stage),
            "right-rail" => Some(body.right_rail),
            _ => layout.pane_rect(pane_id),
        }
    }
}

struct PageLayout {
    header: Rect,
    body: Rect,
    footer: Rect,
}

impl PageLayout {
    fn new(inner: Rect) -> Self {
        let vertical = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Min(24),
                Constraint::Length(3),
            ])
            .split(inner);

        Self {
            header: vertical[0],
            body: vertical[1],
            footer: vertical[2],
        }
    }

    fn pane_rect(&self, pane_id: &str) -> Option<Rect> {
        match pane_id {
            "header" => Some(self.header),
            "body" => Some(self.body),
            "footer" => Some(self.footer),
            _ => None,
        }
    }

    fn known_panes(&self) -> &'static str {
        "header, automata-field, left-rail, center-stage, right-rail, footer"
    }
}

struct BodyLayout {
    left_rail: Rect,
    center_stage: Rect,
    right_rail: Rect,
}

impl BodyLayout {
    fn new(body: Rect) -> Self {
        let inset = Rect::new(
            body.x.saturating_add(1),
            body.y.saturating_add(1),
            body.width.saturating_sub(2),
            body.height.saturating_sub(2),
        );

        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(27),
                Constraint::Length(2),
                Constraint::Percentage(42),
                Constraint::Length(2),
                Constraint::Percentage(27),
            ])
            .split(inset);

        Self {
            left_rail: cols[0],
            center_stage: cols[2],
            right_rail: cols[4],
        }
    }
}

struct HeaderPane;

impl Pane<HeroSnapshot> for HeaderPane {
    fn render(&self, frame: &mut Frame, area: Rect, _ctx: &RenderContext<'_, HeroSnapshot>) {
        let nav = Line::from(vec![
            nav_chip("Cellular Atmosphere", true),
            Span::raw(" "),
            nav_chip("Blog", false),
            Span::raw(" "),
            nav_chip("GitHub", false),
            Span::raw(" "),
            nav_chip("License", false),
            Span::raw(" "),
            nav_chip("Contact", false),
        ]);

        frame.render_widget(
            Paragraph::new(nav).block(
                Block::default()
                    .borders(Borders::BOTTOM)
                    .border_style(Style::default().fg(colors::BORDER)),
            ),
            area,
        );
    }
}

impl TimedPane<HeroSnapshot> for HeaderPane {}

struct LeftRailPane;

impl Pane<HeroSnapshot> for LeftRailPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for LeftRailPane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let ambient = match (elapsed.as_millis() / 800) % 4 {
            0 => "settled",
            1 => "drifting",
            2 => "cohering",
            _ => "holding",
        };
        let text = Text::from(vec![
            Line::from(vec![
                Span::styled(
                    "SUBDUED FIELD",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    "  //  context accumulating in the background",
                    Style::default().fg(colors::MUTED),
                ),
            ]),
            Line::raw(""),
            Line::from(vec![Span::styled(
                "The page breathes behind the copy: a restrained cellular field suggests parsing, propagation, and stabilization without turning the hero into a screensaver.",
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD),
            )]),
            Line::raw(""),
            rail_kv("ambient", ambient),
            rail_kv("story", "structure emerging"),
            rail_kv("surface", "proof over field"),
            rail_kv("model", &format!("{}/{}", ctx.data.selected_provider, ctx.data.selected_model)),
            Line::raw(""),
            bullet("Motion stays behind the panes so the product claim remains primary."),
            bullet("Foreground proof panels read as stable instruments over living system behavior."),
            bullet("The field moves slowly enough to feel computational rather than decorative."),
        ]);

        frame.render_widget(Clear, area);
        frame.render_widget(
            Paragraph::new(text)
                .block(panel_block("Copy Rail"))
                .style(Style::default().bg(colors::BG))
                .wrap(Wrap { trim: true }),
            area,
        );
    }
}

struct CenterStagePane;

impl Pane<HeroSnapshot> for CenterStagePane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for CenterStagePane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let sections = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(10),
                Constraint::Length(6),
                Constraint::Min(6),
            ])
            .split(area);

        let lead = Text::from(vec![
            Line::from(vec![
                Span::styled(
                    "CODE GRAPH CONTEXT",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled("  //  terminal-native and measurable", Style::default().fg(colors::MUTED)),
            ]),
            Line::raw(""),
            Line::from(vec![Span::styled(
                "Ploke turns a repository into structure an LLM can navigate. The cellular background implies context settling into coherent form while the foreground stays clear enough to read in one pass.",
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD),
            )]),
            Line::raw(""),
            Line::from(vec![
                soft_chip("parse"),
                Span::raw(" "),
                soft_chip("index"),
                Span::raw(" "),
                soft_chip("route"),
                Span::raw(" "),
                soft_chip("prove"),
            ]),
        ]);

        let score = Text::from(vec![
            Line::from(vec![
                centered_stat(
                    "success",
                    &format!("{:.1}%", ctx.data.success_rate() * 100.0),
                    colors::SUCCESS,
                ),
                Span::raw("   "),
                centered_stat("batch", &ctx.data.batch_id, colors::ACCENT),
            ]),
            Line::raw(""),
            Line::from(vec![
                Span::styled(
                    format!(" {} solved ", ctx.data.instances_succeeded),
                    Style::default()
                        .fg(colors::BG)
                        .bg(colors::SUCCESS)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::raw(" "),
                Span::styled(
                    format!(" {} failed ", ctx.data.instances_failed),
                    Style::default()
                        .fg(colors::BG)
                        .bg(colors::DANGER)
                        .add_modifier(Modifier::BOLD),
                ),
            ]),
        ]);

        let trace = build_trace_lines(ctx, elapsed);

        frame.render_widget(Clear, sections[0]);
        frame.render_widget(
            Paragraph::new(lead)
                .block(panel_block("Lead"))
                .style(Style::default().bg(colors::BG))
                .wrap(Wrap { trim: true }),
            sections[0],
        );
        frame.render_widget(Clear, sections[1]);
        frame.render_widget(
            Paragraph::new(score)
                .alignment(Alignment::Center)
                .style(Style::default().bg(colors::BG))
                .block(panel_block("Signal")),
            sections[1],
        );
        frame.render_widget(Clear, sections[2]);
        frame.render_widget(
            Paragraph::new(trace)
                .block(panel_block("Field Trace"))
                .style(Style::default().bg(colors::BG))
                .wrap(Wrap { trim: true }),
            sections[2],
        );
    }
}

struct RightRailPane;

impl Pane<HeroSnapshot> for RightRailPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        let text = Text::from(vec![
            Line::from(vec![
                Span::styled(
                    "PROOF RAIL",
                    Style::default()
                        .fg(colors::TEXT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    "  //  evidence remains foreground",
                    Style::default().fg(colors::MUTED),
                ),
            ]),
            Line::raw(""),
            proof_stat("instances", &ctx.data.instances_total.to_string()),
            proof_stat("pass", &ctx.data.instances_succeeded.to_string()),
            proof_stat("fail", &ctx.data.instances_failed.to_string()),
            Line::raw(""),
            proof_task_line(ctx.data.instance_results.first(), 1),
            proof_task_line(ctx.data.instance_results.get(1), 2),
            proof_task_line(ctx.data.instance_results.get(2), 3),
            proof_task_line(ctx.data.instance_results.get(3), 4),
            Line::raw(""),
            Line::from(vec![
                Span::styled("Licensing", Style::default().fg(colors::MUTED)),
                Span::styled(
                    ": GPL-3.0 + business path",
                    Style::default().fg(colors::TEXT),
                ),
            ]),
            Line::from(vec![
                Span::styled("Next", Style::default().fg(colors::MUTED)),
                Span::styled(
                    ": inspect GitHub or contact us",
                    Style::default().fg(colors::TEXT),
                ),
            ]),
        ]);

        frame.render_widget(Clear, area);
        frame.render_widget(
            Paragraph::new(text)
                .block(panel_block("Proof"))
                .style(Style::default().bg(colors::BG))
                .wrap(Wrap { trim: true }),
            area,
        );
    }
}

impl TimedPane<HeroSnapshot> for RightRailPane {}

struct FooterPane;

impl Pane<HeroSnapshot> for FooterPane {
    fn render(&self, frame: &mut Frame, area: Rect, _ctx: &RenderContext<'_, HeroSnapshot>) {
        let footer = Line::from(vec![
            Span::styled(
                "Atmospheric field, stable foreground",
                Style::default().fg(colors::ACCENT),
            ),
            Span::raw("  "),
            Span::styled(
                "GitHub",
                Style::default()
                    .fg(colors::ACCENT)
                    .add_modifier(Modifier::UNDERLINED),
            ),
            Span::raw("  "),
            Span::styled(
                "Blog",
                Style::default()
                    .fg(colors::ACCENT)
                    .add_modifier(Modifier::UNDERLINED),
            ),
            Span::raw("  "),
            Span::styled(
                "Contact",
                Style::default()
                    .fg(colors::ACCENT)
                    .add_modifier(Modifier::UNDERLINED),
            ),
        ]);

        frame.render_widget(
            Paragraph::new(footer).alignment(Alignment::Center).block(
                Block::default()
                    .borders(Borders::TOP)
                    .border_style(Style::default().fg(colors::BORDER)),
            ),
            area,
        );
    }
}

impl TimedPane<HeroSnapshot> for FooterPane {}

fn render_automata_background(frame: &mut Frame, area: Rect, elapsed: Duration) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let text = build_automata_text(area, elapsed);
    frame.render_widget(Paragraph::new(text), area);
}

fn build_automata_text(area: Rect, elapsed: Duration) -> Text<'static> {
    let phase = ((elapsed.as_millis() / 900) % 32) as u32;
    let seed_shift = ((elapsed.as_millis() / 2200) % 9) as usize;
    let width = area.width as usize;
    let height = area.height as usize;
    let mut current = seed_row(width, phase, seed_shift);
    let mut reverse = seed_row(width, phase ^ 0xA5, seed_shift + 3);
    let mut lines = Vec::with_capacity(height);

    for row_idx in 0..height {
        let rule = if ((row_idx as u32 + phase) % 9) < 4 {
            RULE_A
        } else {
            RULE_B
        };
        let reverse_rule = if ((row_idx as u32 + phase) % 7) < 3 {
            RULE_B
        } else {
            RULE_A
        };

        let mut spans = Vec::with_capacity(width);
        for x in 0..width {
            let alive = current[x];
            let mirrored = reverse[width - 1 - x];
            let symbol = match (alive, mirrored, (x + row_idx) % 5) {
                (true, true, _) => '•',
                (true, false, 0 | 1) => '·',
                (true, false, _) => ':',
                (false, true, 0) => '\'',
                (false, true, _) => '.',
                (false, false, 0) => ' ',
                _ => ' ',
            };
            let color = match (alive, mirrored) {
                (true, true) => Color::Rgb(59, 86, 79),
                (true, false) => Color::Rgb(41, 58, 64),
                (false, true) => Color::Rgb(34, 47, 53),
                (false, false) => Color::Rgb(18, 23, 29),
            };
            spans.push(Span::styled(symbol.to_string(), Style::default().fg(color)));
        }
        lines.push(Line::from(spans));
        current = next_row(&current, rule);
        reverse = next_row(&reverse, reverse_rule);
    }

    Text::from(lines)
}

fn seed_row(width: usize, phase: u32, shift: usize) -> Vec<bool> {
    (0..width)
        .map(|x| {
            let n = ((x + shift) as u32)
                .wrapping_mul(1103515245)
                .wrapping_add(phase.wrapping_mul(97).wrapping_add(12345));
            ((n >> 29) & 1) == 1 || ((x + shift + phase as usize) % 17 == 0)
        })
        .collect()
}

fn next_row(row: &[bool], rule: u8) -> Vec<bool> {
    let width = row.len();
    let mut next = Vec::with_capacity(width);
    for x in 0..width {
        let left = row[(x + width - 1) % width];
        let center = row[x];
        let right = row[(x + 1) % width];
        let pattern = ((left as u8) << 2) | ((center as u8) << 1) | (right as u8);
        next.push(((rule >> pattern) & 1) == 1);
    }
    next
}

fn build_trace_lines(ctx: &RenderContext<'_, HeroSnapshot>, elapsed: Duration) -> Text<'static> {
    let phase = match (elapsed.as_millis() / 600) % 4 {
        0 => "seed -> parse",
        1 => "parse -> graph",
        2 => "graph -> retrieval",
        _ => "retrieval -> proof",
    };

    Text::from(vec![
        Line::from(vec![
            Span::styled("> ", Style::default().fg(colors::ACCENT)),
            Span::styled(
                "field remains peripheral while the foreground carries the argument",
                Style::default().fg(colors::TEXT),
            ),
        ]),
        Line::raw(""),
        Line::from(vec![
            Span::styled("phase  ", Style::default().fg(colors::MUTED)),
            Span::styled(phase, Style::default().fg(colors::TEXT)),
        ]),
        Line::from(vec![
            Span::styled("batch  ", Style::default().fg(colors::MUTED)),
            Span::styled(ctx.data.batch_id.clone(), Style::default().fg(colors::TEXT)),
        ]),
        Line::from(vec![
            Span::styled("note   ", Style::default().fg(colors::MUTED)),
            Span::styled(
                "motion is atmospheric; proof remains crisp and primary",
                Style::default().fg(colors::TEXT),
            ),
        ]),
    ])
}

fn rail_kv(label: &'static str, value: &str) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{label:>8} "), Style::default().fg(colors::MUTED)),
        Span::styled(value.to_owned(), Style::default().fg(colors::TEXT)),
    ])
}

fn proof_stat(label: &'static str, value: &str) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{label:>9} "), Style::default().fg(colors::MUTED)),
        Span::styled(value.to_owned(), Style::default().fg(colors::TEXT)),
    ])
}

fn centered_stat(label: &'static str, value: &str, color: Color) -> Span<'static> {
    Span::styled(
        format!(" {label}: {value} "),
        Style::default().fg(colors::BG).bg(color),
    )
}

fn bullet(text: &'static str) -> Line<'static> {
    Line::from(vec![
        Span::styled("▸ ", Style::default().fg(colors::ACCENT)),
        Span::styled(text, Style::default().fg(colors::TEXT)),
    ])
}

fn soft_chip(label: &'static str) -> Span<'static> {
    Span::styled(
        format!(" {label} "),
        Style::default().fg(colors::TEXT).bg(Color::Rgb(23, 30, 36)),
    )
}

fn proof_task_line(result: Option<&HeroInstanceResult>, index: usize) -> Line<'static> {
    if let Some(result) = result {
        let (label, color) = if result.status == "completed" {
            ("PASS", colors::SUCCESS)
        } else {
            ("FAIL", colors::DANGER)
        };
        Line::from(vec![
            Span::styled(format!("{index:02}"), Style::default().fg(colors::MUTED)),
            Span::raw(" "),
            Span::styled(
                format!(" {label} "),
                Style::default()
                    .fg(colors::BG)
                    .bg(color)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" "),
            Span::styled(result.task_id.clone(), Style::default().fg(colors::TEXT)),
        ])
    } else {
        Line::raw("")
    }
}

#[derive(Clone, Debug, Deserialize)]
struct HeroSnapshot {
    batch_id: String,
    selected_model: String,
    selected_provider: String,
    instances_total: u64,
    instances_succeeded: u64,
    instances_failed: u64,
    instance_results: Vec<HeroInstanceResult>,
}

impl HeroSnapshot {
    fn success_rate(&self) -> f64 {
        if self.instances_total == 0 {
            0.0
        } else {
            self.instances_succeeded as f64 / self.instances_total as f64
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
struct HeroInstanceResult {
    task_id: String,
    status: String,
}
