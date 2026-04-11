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

pub struct DashboardHeroV1 {
    hero: HeroSnapshot,
    header: HeaderPane,
    product: ProductPane,
    proof_summary: ProofSummaryPane,
    proof_chart: ProofChartPane,
    proof_instances: ProofInstancesPane,
    footer: FooterPane,
}

impl DashboardHeroV1 {
    pub fn new() -> Self {
        Self {
            hero: serde_json::from_str(HERO_JSON).expect("valid hero eval snapshot"),
            header: HeaderPane,
            product: ProductPane,
            proof_summary: ProofSummaryPane,
            proof_chart: ProofChartPane,
            proof_instances: ProofInstancesPane,
            footer: FooterPane,
        }
    }
}

impl Prototype for DashboardHeroV1 {
    fn name(&self) -> &'static str {
        "dashboard_hero_v1"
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
            .render_timed(frame, layout.header, &ctx, ctx.elapsed);
        self.product
            .render_timed(frame, layout.product, &ctx, ctx.elapsed);
        self.proof_summary
            .render_timed(frame, layout.proof_summary, &ctx, ctx.elapsed);
        self.proof_chart
            .render_timed(frame, layout.proof_chart, &ctx, ctx.elapsed);
        self.proof_instances
            .render_timed(frame, layout.proof_instances, &ctx, ctx.elapsed);
        self.footer
            .render_timed(frame, layout.footer, &ctx, ctx.elapsed);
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
            "header" => self.header.render_timed(frame, area, &ctx, ctx.elapsed),
            "product" => self.product.render_timed(frame, area, &ctx, ctx.elapsed),
            "proof-summary" => self
                .proof_summary
                .render_timed(frame, area, &ctx, ctx.elapsed),
            "proof-chart" => self
                .proof_chart
                .render_timed(frame, area, &ctx, ctx.elapsed),
            "proof-instances" => self
                .proof_instances
                .render_timed(frame, area, &ctx, ctx.elapsed),
            "footer" => self.footer.render_timed(frame, area, &ctx, ctx.elapsed),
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
    product: Rect,
    proof_summary: Rect,
    proof_chart: Rect,
    proof_instances: Rect,
    footer: Rect,
}

impl PageLayout {
    fn new(inner: Rect) -> Self {
        let vertical = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Min(18),
                Constraint::Length(3),
            ])
            .split(inner);

        let body = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(46), Constraint::Percentage(54)])
            .split(vertical[1]);

        let proof = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(7),
                Constraint::Length(6),
                Constraint::Min(8),
            ])
            .split(body[1]);

        Self {
            header: vertical[0],
            product: body[0],
            proof_summary: proof[0],
            proof_chart: proof[1],
            proof_instances: proof[2],
            footer: vertical[2],
        }
    }

    fn pane_rect(&self, pane_id: &str) -> Option<Rect> {
        match pane_id {
            "header" => Some(self.header),
            "product" => Some(self.product),
            "proof-summary" => Some(self.proof_summary),
            "proof-chart" => Some(self.proof_chart),
            "proof-instances" => Some(self.proof_instances),
            "footer" => Some(self.footer),
            _ => None,
        }
    }

    fn known_panes(&self) -> &'static str {
        "header, product, proof-summary, proof-chart, proof-instances, footer"
    }
}

struct HeaderPane;

impl Pane<HeroSnapshot> for HeaderPane {
    fn render(&self, frame: &mut Frame, area: Rect, _ctx: &RenderContext<'_, HeroSnapshot>) {
        let nav = Line::from(vec![
            nav_chip("Product", true),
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

struct ProductPane;

impl Pane<HeroSnapshot> for ProductPane {
    fn render(&self, frame: &mut Frame, area: Rect, _ctx: &RenderContext<'_, HeroSnapshot>) {
        let text = Text::from(vec![
            Line::from(vec![Span::styled(
                "Structural context for code-aware LLM work.",
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD),
            )]),
            Line::raw(""),
            Line::from(vec![
                Span::styled(
                    "Ploke",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    " parses a Rust codebase into a graph so the model can work with structure, not just files and snippets.",
                    Style::default().fg(colors::TEXT),
                ),
            ]),
            Line::raw(""),
            bullet_line("Native parsing into a code graph, not loose repository summaries."),
            bullet_line("Built for terminal-first engineering workflows and deep code inspection."),
            bullet_line("Designed to make model actions more grounded, navigable, and auditable."),
            Line::raw(""),
            Line::from(vec![
                Span::styled(
                    "Dual licensed",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    ": GPL-3.0 for open use, business licensing for commercial deployment.",
                    Style::default().fg(colors::MUTED),
                ),
            ]),
        ]);

        frame.render_widget(
            Paragraph::new(text)
                .block(panel_block("Product"))
                .wrap(Wrap { trim: true }),
            area,
        );
    }
}

impl TimedPane<HeroSnapshot> for ProductPane {}

struct ProofSummaryPane;

impl Pane<HeroSnapshot> for ProofSummaryPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        let success_rate = ctx.data.success_rate();
        let summary = Text::from(vec![
            Line::from(vec![Span::styled(
                "Most recent public eval snapshot",
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD),
            )]),
            Line::raw(""),
            stat_line("Batch", &ctx.data.batch_id),
            stat_line(
                "Model",
                &format!("{}/{}", ctx.data.selected_provider, ctx.data.selected_model),
            ),
            stat_line("Success", &format!("{:.1}%", success_rate * 100.0)),
            stat_line(
                "Solved",
                &format!(
                    "{}/{} instances",
                    ctx.data.instances_succeeded, ctx.data.instances_total
                ),
            ),
        ]);

        frame.render_widget(
            Paragraph::new(summary)
                .block(panel_block("Proof"))
                .wrap(Wrap { trim: true }),
            area,
        );
    }
}

impl TimedPane<HeroSnapshot> for ProofSummaryPane {}

struct ProofChartPane;

impl Pane<HeroSnapshot> for ProofChartPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for ProofChartPane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let scan = animated_scan_marker(elapsed);
        let outcomes = Text::from(vec![
            Line::from(vec![Span::styled(
                "Outcome distribution",
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD),
            )]),
            Line::raw(""),
            segmented_bar_line(
                ctx.data.instances_succeeded,
                ctx.data.instances_failed,
                scan,
            ),
            Line::raw(""),
            Line::from(vec![
                Span::styled(
                    " completed ",
                    Style::default().fg(colors::BG).bg(colors::SUCCESS),
                ),
                Span::raw(" "),
                Span::styled(
                    " failed ",
                    Style::default().fg(colors::BG).bg(colors::DANGER),
                ),
                Span::raw("   "),
                Span::styled(scan.to_string(), Style::default().fg(colors::ACCENT)),
                Span::styled(" scan", Style::default().fg(colors::MUTED)),
            ]),
        ]);

        frame.render_widget(Paragraph::new(outcomes).block(panel_block("Chart")), area);
    }
}

struct ProofInstancesPane;

impl Pane<HeroSnapshot> for ProofInstancesPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        let tasks: Vec<Line<'static>> = ctx
            .data
            .instance_results
            .iter()
            .take(8)
            .map(|result| {
                let (label, color) = if result.status == "completed" {
                    ("PASS", colors::SUCCESS)
                } else {
                    ("FAIL", colors::DANGER)
                };

                Line::from(vec![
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
                .block(panel_block("Selected Instances"))
                .wrap(Wrap { trim: true }),
            area,
        );
    }
}

impl TimedPane<HeroSnapshot> for ProofInstancesPane {}

struct FooterPane;

impl Pane<HeroSnapshot> for FooterPane {
    fn render(&self, frame: &mut Frame, area: Rect, _ctx: &RenderContext<'_, HeroSnapshot>) {
        let footer = Line::from(vec![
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
                "Contact for commercial licensing",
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

fn bullet_line(text: &'static str) -> Line<'static> {
    Line::from(vec![
        Span::styled("■ ", Style::default().fg(colors::ACCENT)),
        Span::styled(text, Style::default().fg(colors::TEXT)),
    ])
}

fn stat_line(label: &'static str, value: &str) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{label:>12} "), Style::default().fg(colors::MUTED)),
        Span::styled(value.to_owned(), Style::default().fg(colors::TEXT)),
    ])
}

fn segmented_bar_line(successes: u64, failures: u64, scan: char) -> Line<'static> {
    let total = successes + failures;
    let width = 32_u64;
    let success_cells = if total == 0 {
        0
    } else {
        (successes * width + total / 2) / total
    };

    let mut cells = Vec::with_capacity(width as usize + 2);
    for index in 0..width {
        let color = if index < success_cells {
            colors::SUCCESS
        } else {
            colors::DANGER
        };
        let symbol = if index == width / 2 { scan } else { '█' };
        cells.push(Span::styled(symbol.to_string(), Style::default().fg(color)));
    }

    cells.push(Span::raw("  "));
    cells.push(Span::styled(
        format!("{successes} success / {failures} failed"),
        Style::default().fg(colors::TEXT),
    ));
    Line::from(cells)
}

fn animated_scan_marker(elapsed: Duration) -> char {
    match (elapsed.as_millis() / 250) % 4 {
        0 => '·',
        1 => 'o',
        2 => 'O',
        _ => '@',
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
