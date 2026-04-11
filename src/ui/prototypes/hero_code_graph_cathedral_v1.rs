use std::{io, time::Duration};

use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};
use serde::Deserialize;

use crate::ui::{
    chrome::{colors, nav_chip, outer_shell_block, panel_block},
    contracts::{Pane, Prototype, RenderContext, TimedPane},
};

const HERO_JSON: &str = include_str!("../../../data/evals/derived/hero.json");
const GRAPH_W: u16 = 45;
const GRAPH_H: u16 = 23;
const GRAPH_NODES: [GraphNode; 15] = [
    GraphNode::new(21, 1, 0),
    GraphNode::new(11, 4, 1),
    GraphNode::new(31, 4, 2),
    GraphNode::new(6, 8, 3),
    GraphNode::new(16, 8, 4),
    GraphNode::new(26, 8, 5),
    GraphNode::new(36, 8, 6),
    GraphNode::new(9, 13, 7),
    GraphNode::new(20, 13, 8),
    GraphNode::new(31, 13, 9),
    GraphNode::new(40, 13, 10),
    GraphNode::new(13, 18, 11),
    GraphNode::new(22, 18, 12),
    GraphNode::new(31, 18, 13),
    GraphNode::new(21, 21, 14),
];
const GRAPH_EDGES: [(usize, usize); 20] = [
    (0, 1),
    (0, 2),
    (1, 3),
    (1, 4),
    (2, 5),
    (2, 6),
    (3, 7),
    (4, 7),
    (4, 8),
    (5, 8),
    (5, 9),
    (6, 9),
    (6, 10),
    (7, 11),
    (8, 11),
    (8, 12),
    (9, 12),
    (9, 13),
    (10, 13),
    (12, 14),
];

pub struct HeroCodeGraphCathedralV1 {
    hero: HeroSnapshot,
    header: HeaderPane,
    left_rail: LeftRailPane,
    cathedral: CathedralPane,
    right_rail: RightRailPane,
    footer: FooterPane,
}

impl HeroCodeGraphCathedralV1 {
    pub fn new() -> Self {
        Self {
            hero: serde_json::from_str(HERO_JSON).expect("valid hero eval snapshot"),
            header: HeaderPane,
            left_rail: LeftRailPane,
            cathedral: CathedralPane,
            right_rail: RightRailPane,
            footer: FooterPane,
        }
    }
}

impl Prototype for HeroCodeGraphCathedralV1 {
    fn name(&self) -> &'static str {
        "hero_code_graph_cathedral_v1"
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
        let ctx = RenderContext {
            data: &self.hero,
            elapsed,
        };

        self.header
            .render_timed(frame, layout.header, &ctx, elapsed);
        self.left_rail
            .render_timed(frame, layout.left_rail, &ctx, elapsed);
        self.cathedral
            .render_timed(frame, layout.cathedral, &ctx, elapsed);
        self.right_rail
            .render_timed(frame, layout.right_rail, &ctx, elapsed);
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
        frame.render_widget(Block::new().style(Style::default().bg(colors::BG)), area);

        let layout = PageLayout::new(outer_shell_block().inner(full_viewport));
        let ctx = RenderContext {
            data: &self.hero,
            elapsed,
        };

        match pane_id {
            "header" => self.header.render_timed(frame, area, &ctx, elapsed),
            "left-rail" => self.left_rail.render_timed(frame, area, &ctx, elapsed),
            "cathedral" => self.cathedral.render_timed(frame, area, &ctx, elapsed),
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
        layout.pane_rect(pane_id)
    }
}

struct PageLayout {
    header: Rect,
    left_rail: Rect,
    cathedral: Rect,
    right_rail: Rect,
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

        let body = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(27),
                Constraint::Percentage(46),
                Constraint::Percentage(27),
            ])
            .split(vertical[1]);

        Self {
            header: vertical[0],
            left_rail: body[0],
            cathedral: body[1],
            right_rail: body[2],
            footer: vertical[2],
        }
    }

    fn pane_rect(&self, pane_id: &str) -> Option<Rect> {
        match pane_id {
            "header" => Some(self.header),
            "left-rail" => Some(self.left_rail),
            "cathedral" => Some(self.cathedral),
            "right-rail" => Some(self.right_rail),
            "footer" => Some(self.footer),
            _ => None,
        }
    }

    fn known_panes(&self) -> &'static str {
        "header, left-rail, cathedral, right-rail, footer"
    }
}

struct HeaderPane;

impl Pane<HeroSnapshot> for HeaderPane {
    fn render(&self, frame: &mut Frame, area: Rect, _ctx: &RenderContext<'_, HeroSnapshot>) {
        let nav = Line::from(vec![
            nav_chip("Graph Cathedral", true),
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
        let pulse = pulse_label(elapsed);
        let model = format!("{}/{}", ctx.data.selected_provider, ctx.data.selected_model);
        let text = Text::from(vec![
            Line::from(vec![
                Span::styled(
                    "CODE GRAPH CATHEDRAL",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled("  //  live structural silhouette", Style::default().fg(colors::MUTED)),
            ]),
            Line::raw(""),
            Line::from(vec![Span::styled(
                "A terminal-native hero built around a breathing dependency nave: nodes, references, and proof surfaces arranged as one legible structure instead of a dashboard of unrelated cards.",
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD),
            )]),
            Line::raw(""),
            rail_kv("pulse", pulse),
            rail_kv("mode", "graph-first context"),
            rail_kv("model", &model),
            rail_kv("shape", "parser -> graph -> proof"),
            Line::raw(""),
            bullet("Parses repository structure into a navigable graph before the model starts guessing."),
            bullet("Keeps the center quiet enough to read, but alive enough to feel computational."),
            bullet("Uses side rails for language and proof so the graph stays the visual anchor."),
            Line::raw(""),
            Line::from(vec![
                soft_chip("rust parser"),
                Span::raw(" "),
                soft_chip("code graph"),
                Span::raw(" "),
                soft_chip("terminal ui"),
            ]),
        ]);

        frame.render_widget(
            Paragraph::new(text)
                .block(panel_block("Intent Rail"))
                .wrap(Wrap { trim: true }),
            area,
        );
    }
}

struct CathedralPane;

impl Pane<HeroSnapshot> for CathedralPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for CathedralPane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let lines = build_graph_lines(area, ctx, elapsed);
        frame.render_widget(
            Paragraph::new(lines)
                .block(panel_block("Code Graph Cathedral"))
                .alignment(Alignment::Center),
            area,
        );
    }
}

struct RightRailPane;

impl Pane<HeroSnapshot> for RightRailPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for RightRailPane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let cadence = match (elapsed.as_millis() / 700) % 4 {
            0 => "syncing edges",
            1 => "holding shape",
            2 => "tracing proof",
            _ => "routing context",
        };

        let success = format!("{:.1}%", ctx.data.success_rate() * 100.0);
        let text = Text::from(vec![
            Line::from(vec![
                Span::styled(
                    "PUBLIC PROOF",
                    Style::default()
                        .fg(colors::TEXT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    "  //  constrained evidence",
                    Style::default().fg(colors::MUTED),
                ),
            ]),
            Line::raw(""),
            proof_stat("batch", &ctx.data.batch_id),
            proof_stat("success", &success),
            proof_stat(
                "instances",
                &format!(
                    "{} pass / {} fail",
                    ctx.data.instances_succeeded, ctx.data.instances_failed
                ),
            ),
            proof_stat("cadence", cadence),
            Line::raw(""),
            Line::from(vec![Span::styled(
                "Observed tasks",
                Style::default()
                    .fg(colors::ACCENT)
                    .add_modifier(Modifier::BOLD),
            )]),
            Line::raw(""),
            proof_task_line(ctx.data.instance_results.first(), 1),
            proof_task_line(ctx.data.instance_results.get(1), 2),
            proof_task_line(ctx.data.instance_results.get(2), 3),
            proof_task_line(ctx.data.instance_results.get(3), 4),
            Line::raw(""),
            Line::from(vec![
                Span::styled("Commercial path", Style::default().fg(colors::MUTED)),
                Span::styled(": business license", Style::default().fg(colors::TEXT)),
            ]),
            Line::from(vec![
                Span::styled("Open path", Style::default().fg(colors::MUTED)),
                Span::styled(": GPL-3.0 source", Style::default().fg(colors::TEXT)),
            ]),
        ]);

        frame.render_widget(
            Paragraph::new(text)
                .block(panel_block("Proof Rail"))
                .wrap(Wrap { trim: true }),
            area,
        );
    }
}

struct FooterPane;

impl Pane<HeroSnapshot> for FooterPane {
    fn render(&self, frame: &mut Frame, area: Rect, _ctx: &RenderContext<'_, HeroSnapshot>) {
        let footer = Line::from(vec![
            Span::styled("Graph-native context", Style::default().fg(colors::ACCENT)),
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
                "Contact for commercial deployment",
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

fn build_graph_lines(
    area: Rect,
    ctx: &RenderContext<'_, HeroSnapshot>,
    elapsed: Duration,
) -> Text<'static> {
    let inner = panel_block("Code Graph Cathedral").inner(area);
    let graph_width = GRAPH_W.min(inner.width.max(1));
    let graph_height = GRAPH_H.min(inner.height.saturating_sub(5).max(8));
    let left_pad = inner.width.saturating_sub(graph_width) / 2;
    let top_pad = inner.height.saturating_sub(graph_height + 4) / 2;

    let pulse_a = ((elapsed.as_millis() / 240) % 6) as u16;
    let pulse_b = ((elapsed.as_millis() / 380) % 7) as u16;

    let mut lines = Vec::new();
    lines.push(Line::from(vec![
        Span::styled(
            " repository translated into structure ",
            Style::default()
                .fg(colors::BG)
                .bg(colors::ACCENT)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            "  node pressure rises and falls with the proof loop",
            Style::default().fg(colors::MUTED),
        ),
    ]));
    lines.push(Line::raw(""));

    for _ in 0..top_pad {
        lines.push(Line::raw(""));
    }

    for y in 0..graph_height {
        let mut spans = Vec::new();
        if left_pad > 0 {
            spans.push(Span::raw(" ".repeat(left_pad as usize)));
        }

        for x in 0..graph_width {
            let mut ch = background_char(x, y, pulse_a, pulse_b);
            let mut style = Style::default().fg(Color::Rgb(26, 34, 42));

            if let Some(edge_style) = edge_at(x, y, pulse_a) {
                ch = edge_style.0;
                style = edge_style.1;
            }

            if let Some(node) = node_at(x, y) {
                let phase = ((elapsed.as_millis() / 180) as usize + node.phase) % 8;
                let active = phase <= 1 || phase == 7;
                ch = if active { '◉' } else { '○' };
                style = if active {
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::Rgb(123, 166, 150))
                };
            }

            spans.push(Span::styled(ch.to_string(), style));
        }

        lines.push(Line::from(spans));
    }

    lines.push(Line::raw(""));
    lines.push(Line::from(vec![
        Span::styled(
            " nave ",
            Style::default().fg(colors::BG).bg(Color::Rgb(67, 110, 94)),
        ),
        Span::styled(
            " parser / refs / types / proof stitched into one silhouette",
            Style::default().fg(colors::MUTED),
        ),
    ]));
    lines.push(Line::from(vec![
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
        Span::styled(
            format!("   phase {}", ((elapsed.as_millis() / 300) % 12) + 1),
            Style::default().fg(colors::MUTED),
        ),
    ]));

    Text::from(lines)
}

fn background_char(x: u16, y: u16, pulse_a: u16, pulse_b: u16) -> char {
    if x % 9 == pulse_a % 9 {
        ':'
    } else if (x + y + pulse_b) % 11 == 0 {
        '.'
    } else if y % 6 == 0 && x % 4 == 0 {
        '·'
    } else {
        ' '
    }
}

fn edge_at(x: u16, y: u16, pulse: u16) -> Option<(char, Style)> {
    for (edge_index, &(from, to)) in GRAPH_EDGES.iter().enumerate() {
        let a = GRAPH_NODES[from];
        let b = GRAPH_NODES[to];

        let dx = b.x.abs_diff(a.x);
        let dy = b.y.abs_diff(a.y);
        let sx = if a.x < b.x { 1_i32 } else { -1_i32 };
        let sy = if a.y < b.y { 1_i32 } else { -1_i32 };

        let mut cx = i32::from(a.x);
        let mut cy = i32::from(a.y);
        let mut err = i32::from(dx) - i32::from(dy);

        loop {
            if cx == i32::from(x) && cy == i32::from(y) {
                let bright = ((pulse as usize + edge_index) % 7) <= 1;
                let color = if bright {
                    Color::Rgb(78, 141, 121)
                } else {
                    Color::Rgb(44, 63, 72)
                };
                return Some((edge_glyph(a.x, a.y, b.x, b.y), Style::default().fg(color)));
            }
            if cx == i32::from(b.x) && cy == i32::from(b.y) {
                break;
            }
            let err2 = err * 2;
            if err2 > -i32::from(dy) {
                err -= i32::from(dy);
                cx += sx;
            }
            if err2 < i32::from(dx) {
                err += i32::from(dx);
                cy += sy;
            }
        }
    }

    None
}

fn edge_glyph(x1: u16, y1: u16, x2: u16, y2: u16) -> char {
    if y1 == y2 {
        '─'
    } else if x1 == x2 {
        '│'
    } else if (x1 < x2 && y1 < y2) || (x1 > x2 && y1 > y2) {
        '╲'
    } else {
        '╱'
    }
}

fn node_at(x: u16, y: u16) -> Option<GraphNode> {
    GRAPH_NODES
        .iter()
        .copied()
        .find(|node| node.x == x && node.y == y)
}

fn pulse_label(elapsed: Duration) -> &'static str {
    match (elapsed.as_millis() / 450) % 4 {
        0 => "low orbit",
        1 => "lift",
        2 => "peak",
        _ => "settle",
    }
}

fn rail_kv(label: &'static str, value: &str) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{label:>8} "), Style::default().fg(colors::MUTED)),
        Span::styled(value.to_owned(), Style::default().fg(colors::TEXT)),
    ])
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
        Style::default().fg(colors::TEXT).bg(Color::Rgb(24, 32, 39)),
    )
}

fn proof_stat(label: &'static str, value: &str) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{label:>9} "), Style::default().fg(colors::MUTED)),
        Span::styled(value.to_owned(), Style::default().fg(colors::TEXT)),
    ])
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

#[derive(Clone, Copy)]
struct GraphNode {
    x: u16,
    y: u16,
    phase: usize,
}

impl GraphNode {
    const fn new(x: u16, y: u16, phase: usize) -> Self {
        Self { x, y, phase }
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
