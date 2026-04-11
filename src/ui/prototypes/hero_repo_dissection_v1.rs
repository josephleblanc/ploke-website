use std::{io, time::Duration};

use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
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

pub struct HeroRepoDissectionV1 {
    hero: HeroSnapshot,
    header: HeaderPane,
    anatomy: AnatomyPane,
    graph: GraphExtractionPane,
    evidence: EvalEvidencePane,
    deployment: DeploymentPane,
}

impl HeroRepoDissectionV1 {
    pub fn new() -> Self {
        Self {
            hero: serde_json::from_str(HERO_JSON).expect("valid hero eval snapshot"),
            header: HeaderPane,
            anatomy: AnatomyPane,
            graph: GraphExtractionPane,
            evidence: EvalEvidencePane,
            deployment: DeploymentPane,
        }
    }
}

impl Prototype for HeroRepoDissectionV1 {
    fn name(&self) -> &'static str {
        "hero_repo_dissection_v1"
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
        self.anatomy
            .render_timed(frame, layout.anatomy, &ctx, elapsed);
        self.graph.render_timed(frame, layout.graph, &ctx, elapsed);
        self.evidence
            .render_timed(frame, layout.evidence, &ctx, elapsed);
        self.deployment
            .render_timed(frame, layout.deployment, &ctx, elapsed);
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
            "anatomy" => self.anatomy.render_timed(frame, area, &ctx, elapsed),
            "graph" => self.graph.render_timed(frame, area, &ctx, elapsed),
            "evidence" => self.evidence.render_timed(frame, area, &ctx, elapsed),
            "deployment" => self.deployment.render_timed(frame, area, &ctx, elapsed),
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
    anatomy: Rect,
    graph: Rect,
    evidence: Rect,
    deployment: Rect,
}

impl PageLayout {
    fn new(inner: Rect) -> Self {
        let vertical = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Min(18),
                Constraint::Length(7),
            ])
            .split(inner);

        let body = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(44), Constraint::Percentage(56)])
            .split(vertical[1]);

        let right = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(12), Constraint::Min(9)])
            .split(body[1]);

        Self {
            header: vertical[0],
            anatomy: body[0],
            graph: right[0],
            evidence: right[1],
            deployment: vertical[2],
        }
    }

    fn pane_rect(&self, pane_id: &str) -> Option<Rect> {
        match pane_id {
            "header" => Some(self.header),
            "anatomy" => Some(self.anatomy),
            "graph" => Some(self.graph),
            "evidence" => Some(self.evidence),
            "deployment" => Some(self.deployment),
            _ => None,
        }
    }

    fn known_panes(&self) -> &'static str {
        "header, anatomy, graph, evidence, deployment"
    }
}

struct HeaderPane;

impl Pane<HeroSnapshot> for HeaderPane {
    fn render(&self, frame: &mut Frame, area: Rect, _ctx: &RenderContext<'_, HeroSnapshot>) {
        let nav = Line::from(vec![
            nav_chip("Case Board", true),
            Span::raw(" "),
            nav_chip("Blog", false),
            Span::raw(" "),
            nav_chip("GitHub", false),
            Span::raw(" "),
            nav_chip("License", false),
            Span::raw(" "),
            nav_chip("Contact", false),
        ]);

        let widget = Paragraph::new(nav).block(
            Block::default()
                .borders(Borders::BOTTOM)
                .border_style(Style::default().fg(colors::BORDER)),
        );
        frame.render_widget(widget, area);
    }
}

impl TimedPane<HeroSnapshot> for HeaderPane {}

struct AnatomyPane;

impl Pane<HeroSnapshot> for AnatomyPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for AnatomyPane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let rows = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(7), Constraint::Min(8)])
            .split(area);

        let scan_slot = scan_slot(elapsed);
        let body = Text::from(vec![
            Line::from(vec![
                Span::styled(
                    "REPOSITORY ANATOMY",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled("  //  case file 07", Style::default().fg(colors::MUTED)),
            ]),
            Line::raw(""),
            Line::from(vec![
                Span::styled("workspace", Style::default().fg(colors::TEXT)),
                Span::styled("  ->  ", Style::default().fg(colors::MUTED)),
                Span::styled(
                    "protocols, prototypes, snapshots",
                    Style::default().fg(colors::TEXT),
                ),
            ]),
            Line::from(vec![
                scan_marker("parser", scan_slot == 0),
                Span::styled(" code graph extraction", Style::default().fg(colors::TEXT)),
            ]),
            Line::from(vec![
                scan_marker("evals", scan_slot == 1),
                Span::styled(
                    " public evidence and regression proof",
                    Style::default().fg(colors::TEXT),
                ),
            ]),
            Line::from(vec![
                scan_marker("web", scan_slot == 2),
                Span::styled(
                    " wasm + browser delivery",
                    Style::default().fg(colors::TEXT),
                ),
            ]),
            Line::from(vec![
                scan_marker("license", scan_slot == 3),
                Span::styled(
                    " GPL-3.0 + business license",
                    Style::default().fg(colors::TEXT),
                ),
            ]),
        ]);

        frame.render_widget(
            Paragraph::new(body)
                .block(panel_block("Repository Anatomy"))
                .wrap(Wrap { trim: true }),
            rows[0],
        );

        let glyphs = ["┌", "│", "└"];
        let report = Text::from(vec![
            Line::from(vec![
                Span::styled(
                    "Observed structure",
                    Style::default()
                        .fg(colors::TEXT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled("  //  live scan", Style::default().fg(colors::MUTED)),
            ]),
            Line::raw(""),
            anatomy_row("batch", &ctx.data.batch_id),
            anatomy_row("model", &format!("{}/{}", ctx.data.selected_provider, ctx.data.selected_model)),
            anatomy_row("attempted", &ctx.data.instances_attempted.to_string()),
            anatomy_row("succeeded", &ctx.data.instances_succeeded.to_string()),
            Line::raw(""),
            Line::from(vec![
                Span::styled(glyphs[elapsed_phase(elapsed, 3)], Style::default().fg(colors::ACCENT)),
                Span::raw(" "),
                Span::styled(
                    "The board favors structure over decoration. Each region is pinned to an evidence class.",
                    Style::default().fg(colors::MUTED),
                ),
            ]),
        ]);

        frame.render_widget(
            Paragraph::new(report)
                .block(panel_block("Evidence Index"))
                .wrap(Wrap { trim: true }),
            rows[1],
        );
    }
}

struct GraphExtractionPane;

impl Pane<HeroSnapshot> for GraphExtractionPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for GraphExtractionPane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let split = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Length(26), Constraint::Min(12)])
            .split(area);

        frame.render_widget(
            Paragraph::new(Text::from(vec![
                Line::from(vec![
                    Span::styled(
                        "GRAPH EXTRACTION",
                        Style::default()
                            .fg(colors::ACCENT)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled("  //  parsed live", Style::default().fg(colors::MUTED)),
                ]),
                Line::raw(""),
                Line::from(vec![
                    Span::styled("nodes", Style::default().fg(colors::MUTED)),
                    Span::raw("        "),
                    Span::styled(
                        format!("{:>3}", ctx.data.instances_total),
                        Style::default()
                            .fg(colors::TEXT)
                            .add_modifier(Modifier::BOLD),
                    ),
                ]),
                Line::from(vec![
                    Span::styled("edges", Style::default().fg(colors::MUTED)),
                    Span::raw("        "),
                    Span::styled(
                        format!("{:>3}", ctx.data.instances_attempted.saturating_mul(2)),
                        Style::default().fg(colors::TEXT),
                    ),
                ]),
                Line::from(vec![
                    Span::styled("signal", Style::default().fg(colors::MUTED)),
                    Span::raw("       "),
                    Span::styled(
                        format!("{:.1}%", ctx.data.success_rate() * 100.0),
                        Style::default()
                            .fg(colors::SUCCESS)
                            .add_modifier(Modifier::BOLD),
                    ),
                ]),
                Line::raw(""),
                Line::from(vec![
                    Span::styled("scan", Style::default().fg(colors::ACCENT)),
                    Span::raw(" "),
                    Span::styled(scan_ramp(elapsed), Style::default().fg(colors::TEXT)),
                ]),
            ]))
            .block(panel_block("Extraction Board"))
            .wrap(Wrap { trim: true }),
            split[0],
        );

        let graph = graph_diagram(elapsed);
        frame.render_widget(
            Paragraph::new(graph)
                .block(panel_block("Graph Silhouette"))
                .wrap(Wrap { trim: true }),
            split[1],
        );
    }
}

struct EvalEvidencePane;

impl Pane<HeroSnapshot> for EvalEvidencePane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for EvalEvidencePane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        ctx: &RenderContext<'_, HeroSnapshot>,
        _elapsed: Duration,
    ) {
        let rows = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(5), Constraint::Min(5)])
            .split(area);

        let summary = Text::from(vec![
            Line::from(vec![
                Span::styled(
                    "EVAL EVIDENCE",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled("  //  public snapshot", Style::default().fg(colors::MUTED)),
            ]),
            Line::raw(""),
            Line::from(vec![
                Span::styled("batch", Style::default().fg(colors::MUTED)),
                Span::raw("    "),
                Span::styled(&ctx.data.batch_id, Style::default().fg(colors::TEXT)),
            ]),
            Line::from(vec![
                Span::styled("model", Style::default().fg(colors::MUTED)),
                Span::raw("    "),
                Span::styled(
                    format!("{}/{}", ctx.data.selected_provider, ctx.data.selected_model),
                    Style::default().fg(colors::TEXT),
                ),
            ]),
            Line::from(vec![
                Span::styled("signal", Style::default().fg(colors::MUTED)),
                Span::raw("   "),
                Span::styled(
                    format!("{:.1}%", ctx.data.success_rate() * 100.0),
                    Style::default()
                        .fg(colors::SUCCESS)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::raw("   "),
                Span::styled(
                    format!(
                        "{} solved / {} failed",
                        ctx.data.instances_succeeded, ctx.data.instances_failed
                    ),
                    Style::default().fg(colors::TEXT),
                ),
            ]),
        ]);

        let summary_cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Length(30), Constraint::Min(10)])
            .split(rows[0]);

        frame.render_widget(
            Paragraph::new(summary)
                .block(panel_block("Evidence Summary"))
                .wrap(Wrap { trim: true }),
            summary_cols[0],
        );

        let score = Text::from(vec![
            Line::from(vec![
                Span::styled(
                    "Success rate",
                    Style::default()
                        .fg(colors::TEXT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!("  {:.1}%", ctx.data.success_rate() * 100.0),
                    Style::default().fg(colors::SUCCESS),
                ),
            ]),
            Line::raw(""),
            Line::from(vec![
                Span::styled("pass", Style::default().fg(colors::SUCCESS)),
                Span::raw(" "),
                Span::styled(
                    ctx.data.instances_succeeded.to_string(),
                    Style::default().fg(colors::TEXT),
                ),
                Span::raw("   "),
                Span::styled("fail", Style::default().fg(colors::DANGER)),
                Span::raw(" "),
                Span::styled(
                    ctx.data.instances_failed.to_string(),
                    Style::default().fg(colors::TEXT),
                ),
            ]),
        ]);

        frame.render_widget(
            Paragraph::new(score)
                .block(panel_block("Signal"))
                .wrap(Wrap { trim: true }),
            summary_cols[1],
        );

        let tasks: Vec<Line<'static>> = ctx
            .data
            .instance_results
            .iter()
            .take(5)
            .enumerate()
            .map(|(index, result)| {
                let (label, color) = if result.status == "completed" {
                    ("PASS", colors::SUCCESS)
                } else {
                    ("FAIL", colors::DANGER)
                };

                Line::from(vec![
                    Span::styled(
                        format!("{:02}", index + 1),
                        Style::default().fg(colors::MUTED),
                    ),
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
            })
            .collect();

        frame.render_widget(
            Paragraph::new(Text::from(tasks))
                .block(panel_block("Instance Evidence"))
                .wrap(Wrap { trim: true }),
            rows[1],
        );
    }
}

struct DeploymentPane;

impl Pane<HeroSnapshot> for DeploymentPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        let text = Text::from(vec![
            Line::from(vec![
                Span::styled(
                    "DEPLOYMENT / LICENSE",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled("  //  exit paths", Style::default().fg(colors::MUTED)),
            ]),
            Line::raw(""),
            Line::from(vec![
                Span::styled("open source", Style::default().fg(colors::TEXT)),
                Span::raw("   "),
                Span::styled("github", Style::default().fg(colors::ACCENT)),
                Span::raw("   "),
                Span::styled("blog", Style::default().fg(colors::ACCENT)),
                Span::raw("   "),
                Span::styled("contact", Style::default().fg(colors::ACCENT)),
            ]),
            Line::from(vec![
                Span::styled("commercial", Style::default().fg(colors::TEXT)),
                Span::raw("   "),
                Span::styled(
                    "business license for embedded use and support",
                    Style::default().fg(colors::MUTED),
                ),
            ]),
            Line::from(vec![
                Span::styled("proof line", Style::default().fg(colors::TEXT)),
                Span::raw("   "),
                Span::styled(
                    format!(
                        "{} solved / {} failed on {}",
                        ctx.data.instances_succeeded, ctx.data.instances_failed, ctx.data.batch_id
                    ),
                    Style::default().fg(colors::ACCENT),
                ),
            ]),
        ]);

        frame.render_widget(
            Paragraph::new(text)
                .alignment(Alignment::Center)
                .block(
                    Block::default()
                        .borders(Borders::TOP)
                        .border_style(Style::default().fg(colors::BORDER)),
                )
                .wrap(Wrap { trim: true }),
            area,
        );
    }
}

impl TimedPane<HeroSnapshot> for DeploymentPane {}

fn scan_slot(elapsed: Duration) -> u8 {
    ((elapsed.as_millis() / 280) % 4) as u8
}

fn elapsed_phase(elapsed: Duration, modulo: usize) -> usize {
    ((elapsed.as_millis() / 300) as usize) % modulo
}

fn scan_marker(label: &'static str, active: bool) -> Span<'static> {
    let glyph = if active { "▶" } else { "·" };
    let color = if active {
        colors::ACCENT
    } else {
        colors::MUTED
    };
    Span::styled(
        format!("{glyph} {label:>8}"),
        Style::default().fg(color).add_modifier(Modifier::BOLD),
    )
}

fn anatomy_row(label: &'static str, value: &str) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{label:>10} "), Style::default().fg(colors::MUTED)),
        Span::styled(value.to_string(), Style::default().fg(colors::TEXT)),
    ])
}

fn scan_ramp(elapsed: Duration) -> String {
    let phase = (elapsed.as_millis() / 180) as usize;
    let width = 18;
    (0..width)
        .map(|i| {
            if i < (phase % (width + 1)) {
                '━'
            } else if i == (phase % (width + 1)) {
                '╸'
            } else {
                '·'
            }
        })
        .collect()
}

fn graph_diagram(elapsed: Duration) -> Text<'static> {
    let phase = (elapsed.as_millis() / 260) as usize;
    let node_styles = [
        Style::default().fg(colors::MUTED),
        Style::default()
            .fg(colors::ACCENT)
            .add_modifier(Modifier::BOLD),
        Style::default().fg(colors::TEXT),
    ];
    let node = |index: usize| -> &'static str {
        match (phase + index) % 3 {
            0 => "○",
            1 => "◉",
            _ => "●",
        }
    };
    let edge = |index: usize| -> &'static str {
        match (phase + index) % 2 {
            0 => "─",
            _ => "╱",
        }
    };

    Text::from(vec![
        Line::from(vec![
            Span::styled("      ", node_styles[0]),
            Span::styled(node(0), node_styles[1]),
            Span::styled(edge(0), node_styles[2]),
            Span::styled(node(1), node_styles[2]),
            Span::raw("   "),
            Span::styled(node(2), node_styles[0]),
        ]),
        Line::from(vec![
            Span::styled("   ", node_styles[0]),
            Span::styled(node(3), node_styles[2]),
            Span::styled(edge(1), node_styles[2]),
            Span::styled(node(4), node_styles[1]),
            Span::styled(edge(2), node_styles[2]),
            Span::styled(node(5), node_styles[2]),
        ]),
        Line::from(vec![
            Span::styled("   ", node_styles[0]),
            Span::styled("╲", node_styles[0]),
            Span::styled(" ", node_styles[0]),
            Span::styled(node(6), node_styles[1]),
            Span::styled(" ", node_styles[0]),
            Span::styled("╱", node_styles[0]),
        ]),
        Line::from(vec![
            Span::styled("      ", node_styles[0]),
            Span::styled("graph", Style::default().fg(colors::ACCENT)),
            Span::raw(" "),
            Span::styled("silhouette", Style::default().fg(colors::TEXT)),
        ]),
        Line::raw(""),
        Line::from(vec![
            Span::styled("nodes", Style::default().fg(colors::MUTED)),
            Span::raw("  "),
            Span::styled("pulsing", Style::default().fg(colors::TEXT)),
            Span::raw("  "),
            Span::styled("edges", Style::default().fg(colors::MUTED)),
            Span::raw("  "),
            Span::styled("tracking", Style::default().fg(colors::TEXT)),
        ]),
    ])
}

#[derive(Debug, Deserialize)]
struct HeroSnapshot {
    batch_id: String,
    selected_model: String,
    selected_provider: String,
    instances_total: u64,
    instances_attempted: u64,
    instances_succeeded: u64,
    instances_failed: u64,
    instance_results: Vec<HeroInstanceResult>,
}

#[derive(Debug, Deserialize)]
struct HeroInstanceResult {
    task_id: String,
    status: String,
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
