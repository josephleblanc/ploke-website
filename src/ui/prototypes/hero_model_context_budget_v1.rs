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

pub struct HeroModelContextBudgetV1 {
    hero: HeroSnapshot,
    header: HeaderPane,
    claim: ClaimPane,
    compare: ComparePane,
    proof: ProofPane,
    footer: FooterPane,
}

impl HeroModelContextBudgetV1 {
    pub fn new() -> Self {
        Self {
            hero: serde_json::from_str(HERO_JSON).expect("valid hero eval snapshot"),
            header: HeaderPane,
            claim: ClaimPane,
            compare: ComparePane,
            proof: ProofPane,
            footer: FooterPane,
        }
    }
}

impl Prototype for HeroModelContextBudgetV1 {
    fn name(&self) -> &'static str {
        "hero_model_context_budget_v1"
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
        self.claim.render_timed(frame, layout.claim, &ctx, elapsed);
        self.compare
            .render_timed(frame, layout.compare, &ctx, elapsed);
        self.proof.render_timed(frame, layout.proof, &ctx, elapsed);
        self.footer
            .render_timed(frame, layout.footer, &ctx, elapsed);
    }

    fn render_pane(
        &self,
        frame: &mut Frame,
        _full_viewport: Rect,
        pane_id: &str,
        elapsed: Duration,
    ) -> io::Result<()> {
        let area = frame.area();
        frame.render_widget(Block::new().style(Style::default().bg(colors::BG)), area);

        let ctx = RenderContext {
            data: &self.hero,
            elapsed,
        };

        match pane_id {
            "header" => self.header.render_timed(frame, area, &ctx, elapsed),
            "claim" => self.claim.render_timed(frame, area, &ctx, elapsed),
            "compare" => self.compare.render_timed(frame, area, &ctx, elapsed),
            "proof" => self.proof.render_timed(frame, area, &ctx, elapsed),
            "footer" => self.footer.render_timed(frame, area, &ctx, elapsed),
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "unknown pane id: expected header, claim, compare, proof, footer",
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
    claim: Rect,
    compare: Rect,
    proof: Rect,
    footer: Rect,
}

impl PageLayout {
    fn new(inner: Rect) -> Self {
        let vertical = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Length(8),
                Constraint::Min(16),
                Constraint::Length(8),
                Constraint::Length(3),
            ])
            .split(inner);

        Self {
            header: vertical[0],
            claim: vertical[1],
            compare: vertical[2],
            proof: vertical[3],
            footer: vertical[4],
        }
    }

    fn pane_rect(&self, pane_id: &str) -> Option<Rect> {
        match pane_id {
            "header" => Some(self.header),
            "claim" => Some(self.claim),
            "compare" => Some(self.compare),
            "proof" => Some(self.proof),
            "footer" => Some(self.footer),
            _ => None,
        }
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

struct ClaimPane;

impl Pane<HeroSnapshot> for ClaimPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for ClaimPane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let pulse = (elapsed.as_millis() / 500) % 2;
        let primary = if pulse == 0 {
            Style::default()
                .fg(colors::ACCENT)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default()
                .fg(colors::TEXT)
                .add_modifier(Modifier::BOLD)
        };

        let budget = format!(
            "{} total cases, {} pass, {} fail",
            ctx.data.instances_total, ctx.data.instances_succeeded, ctx.data.instances_failed
        );

        let text = Text::from(vec![
            Line::from(vec![
                Span::styled(
                    "CONTEXT BUDGET, SPENT ON STRUCTURE",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled("  //  not file stuffing", Style::default().fg(colors::MUTED)),
            ]),
            Line::raw(""),
            Line::from(vec![Span::styled(
                "Ploke gives the model a code graph neighborhood instead of wasting the budget on irrelevant file dumps.",
                primary,
            )]),
            Line::raw(""),
            Line::from(vec![
                Span::styled("Signal", Style::default().fg(colors::MUTED)),
                Span::raw("  "),
                Span::styled(
                    "structure-first retrieval, grounded answers, audit-friendly proof",
                    Style::default().fg(colors::TEXT),
                ),
            ]),
            Line::from(vec![
                Span::styled("Proof set", Style::default().fg(colors::MUTED)),
                Span::raw("  "),
                Span::styled(budget, Style::default().fg(colors::TEXT)),
            ]),
        ]);

        frame.render_widget(
            Paragraph::new(text)
                .block(panel_block("Context Budget"))
                .wrap(Wrap { trim: true }),
            area,
        );
    }
}

struct ComparePane;

impl Pane<HeroSnapshot> for ComparePane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for ComparePane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let columns = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(35),
                Constraint::Percentage(30),
                Constraint::Percentage(35),
            ])
            .split(area);

        frame.render_widget(
            Paragraph::new(raw_context_text(ctx, elapsed))
                .block(panel_block("Raw File Stuffing"))
                .wrap(Wrap { trim: true }),
            columns[0],
        );
        frame.render_widget(
            Paragraph::new(budget_meter_text(elapsed))
                .block(panel_block("Budget Meter"))
                .wrap(Wrap { trim: true }),
            columns[1],
        );
        frame.render_widget(
            Paragraph::new(graph_context_text(ctx, elapsed))
                .block(panel_block("Graph-Selected Context"))
                .wrap(Wrap { trim: true }),
            columns[2],
        );
    }
}

struct ProofPane;

impl Pane<HeroSnapshot> for ProofPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for ProofPane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let rate = ctx.data.success_rate();
        let structure_cost = ((1.0 - rate) * 100.0).round() as u64;

        let mut rows = vec![
            Line::from(vec![
                Span::styled(
                    "PROOF SNAPSHOT",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled("  //  eval evidence", Style::default().fg(colors::MUTED)),
            ]),
            Line::raw(""),
            stat_line("batch", &ctx.data.batch_id),
            stat_line(
                "provider/model",
                &format!("{}/{}", ctx.data.selected_provider, ctx.data.selected_model),
            ),
            stat_line(
                "pass / fail",
                &format!(
                    "{} / {}",
                    ctx.data.instances_succeeded, ctx.data.instances_failed
                ),
            ),
            stat_line("success", &format!("{:.1}%", rate * 100.0)),
            Line::raw(""),
            budget_bar(
                "pass",
                ctx.data.instances_succeeded,
                ctx.data.instances_total,
                colors::SUCCESS,
                20,
                elapsed,
            ),
            budget_bar(
                "fail",
                ctx.data.instances_failed,
                ctx.data.instances_total,
                colors::DANGER,
                20,
                elapsed,
            ),
            Line::from(vec![
                Span::styled("structure cost", Style::default().fg(colors::MUTED)),
                Span::raw("  "),
                Span::styled(
                    format!("{} of 100 budget units", structure_cost),
                    Style::default().fg(colors::TEXT),
                ),
            ]),
            Line::raw(""),
            Line::from(vec![
                Span::styled("selected instances", Style::default().fg(colors::MUTED)),
                Span::raw("  "),
                Span::styled("first three eval rows", Style::default().fg(colors::TEXT)),
            ]),
        ];

        rows.extend(selected_instance_lines(ctx));

        frame.render_widget(
            Paragraph::new(Text::from(rows))
                .block(panel_block("Evidence"))
                .wrap(Wrap { trim: true }),
            area,
        );
    }
}

struct FooterPane;

impl Pane<HeroSnapshot> for FooterPane {
    fn render(&self, frame: &mut Frame, area: Rect, _ctx: &RenderContext<'_, HeroSnapshot>) {
        let text = Text::from(vec![
            Line::from(vec![
                Span::styled(
                    "GPL-3.0",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    "  //  business license available",
                    Style::default().fg(colors::MUTED),
                ),
            ]),
            Line::from(vec![
                Span::styled("GitHub", Style::default().fg(colors::TEXT)),
                Span::raw("  "),
                Span::styled("Blog", Style::default().fg(colors::TEXT)),
                Span::raw("  "),
                Span::styled("License", Style::default().fg(colors::TEXT)),
                Span::raw("  "),
                Span::styled("Contact", Style::default().fg(colors::TEXT)),
            ]),
        ]);

        frame.render_widget(
            Paragraph::new(text)
                .alignment(Alignment::Left)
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

impl TimedPane<HeroSnapshot> for FooterPane {}

fn raw_context_text(ctx: &RenderContext<'_, HeroSnapshot>, elapsed: Duration) -> Text<'static> {
    let pulse = (elapsed.as_millis() / 500) % 3;
    let lines = vec![
        Line::from(vec![
            Span::styled(
                "FILES ONLY",
                Style::default()
                    .fg(colors::DANGER)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "  //  context budget burned on text",
                Style::default().fg(colors::MUTED),
            ),
        ]),
        Line::raw(""),
        Line::from(vec![
            Span::styled("src/", style_for_slot(0, pulse, colors::DANGER)),
            Span::raw("  "),
            Span::styled(
                "lots of unrelated lines",
                style_for_slot(1, pulse, colors::TEXT),
            ),
        ]),
        Line::from(vec![
            Span::styled("docs/", style_for_slot(1, pulse, colors::DANGER)),
            Span::raw("  "),
            Span::styled(
                "more prose than signal",
                style_for_slot(2, pulse, colors::TEXT),
            ),
        ]),
        Line::from(vec![
            Span::styled("grep", style_for_slot(2, pulse, colors::DANGER)),
            Span::raw("  "),
            Span::styled(
                "repeat, widen, repeat",
                style_for_slot(0, pulse, colors::TEXT),
            ),
        ]),
        Line::raw(""),
        Line::from(vec![
            Span::styled("Waste", Style::default().fg(colors::MUTED)),
            Span::raw("  "),
            Span::styled(
                format!(
                    "{} / {} cases lose focus",
                    ctx.data.instances_failed, ctx.data.instances_total
                ),
                Style::default().fg(colors::TEXT),
            ),
        ]),
    ];

    Text::from(lines)
}

fn graph_context_text(ctx: &RenderContext<'_, HeroSnapshot>, elapsed: Duration) -> Text<'static> {
    let pulse = (elapsed.as_millis() / 500) % 3;
    let lines = vec![
        Line::from(vec![
            Span::styled(
                "GRAPH FIRST",
                Style::default()
                    .fg(colors::SUCCESS)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "  //  graph neighborhood selected",
                Style::default().fg(colors::MUTED),
            ),
        ]),
        Line::raw(""),
        Line::from(vec![
            Span::styled("symbol", style_for_slot(0, pulse, colors::SUCCESS)),
            Span::raw("  "),
            Span::styled(
                "definitions, callers, tests",
                style_for_slot(1, pulse, colors::TEXT),
            ),
        ]),
        Line::from(vec![
            Span::styled("budget", style_for_slot(1, pulse, colors::SUCCESS)),
            Span::raw("  "),
            Span::styled(
                "spent on related code, not noise",
                style_for_slot(2, pulse, colors::TEXT),
            ),
        ]),
        Line::from(vec![
            Span::styled("proof", style_for_slot(2, pulse, colors::SUCCESS)),
            Span::raw("  "),
            Span::styled(
                format!(
                    "{} pass / {} fail",
                    ctx.data.instances_succeeded, ctx.data.instances_failed
                ),
                Style::default().fg(colors::TEXT),
            ),
        ]),
        Line::raw(""),
        Line::from(vec![
            Span::styled("Benefit", Style::default().fg(colors::MUTED)),
            Span::raw("  "),
            Span::styled(
                "more structure per token, less irrelevant context",
                Style::default().fg(colors::TEXT),
            ),
        ]),
    ];

    Text::from(lines)
}

fn budget_meter_text(elapsed: Duration) -> Text<'static> {
    let lines = vec![
        Line::from(vec![
            Span::styled(
                "BUDGET METER",
                Style::default()
                    .fg(colors::ACCENT)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "  //  raw text vs graph context",
                Style::default().fg(colors::MUTED),
            ),
        ]),
        Line::raw(""),
        budget_bar("raw text", 84, 100, colors::DANGER, 16, elapsed),
        budget_bar("graph ctx", 28, 100, colors::SUCCESS, 16, elapsed),
        Line::raw(""),
        budget_bar("symbols", 10, 28, colors::ACCENT, 16, elapsed),
        budget_bar("callers", 7, 28, colors::SUCCESS, 16, elapsed),
        budget_bar("tests", 6, 28, colors::TEXT, 16, elapsed),
        budget_bar("docs", 5, 28, colors::MUTED, 16, elapsed),
        Line::raw(""),
        Line::from(vec![
            Span::styled("budget story", Style::default().fg(colors::MUTED)),
            Span::raw("  "),
            Span::styled(
                "raw files burn tokens; graph neighborhoods buy signal",
                Style::default().fg(colors::TEXT),
            ),
        ]),
    ];

    Text::from(lines)
}

fn stat_line(label: &'static str, value: &str) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{label:>15} "), Style::default().fg(colors::MUTED)),
        Span::styled(value.to_owned(), Style::default().fg(colors::TEXT)),
    ])
}

fn budget_bar(
    label: &'static str,
    filled: u64,
    total: u64,
    color: ratatui::style::Color,
    width: usize,
    elapsed: Duration,
) -> Line<'static> {
    let ratio = if total == 0 {
        0.0
    } else {
        filled as f64 / total as f64
    };
    let filled_cells = (ratio.clamp(0.0, 1.0) * width as f64).round() as usize;
    let marker = match (elapsed.as_millis() / 250) % 4 {
        0 => '·',
        1 => 'o',
        2 => 'O',
        _ => '@',
    };

    let mut spans = Vec::with_capacity(width + 3);
    for index in 0..width {
        let symbol = if index == filled_cells.saturating_sub(1) {
            marker
        } else if index < filled_cells {
            '█'
        } else {
            '░'
        };
        spans.push(Span::styled(
            symbol.to_string(),
            Style::default().fg(if index < filled_cells {
                color
            } else {
                colors::MUTED
            }),
        ));
    }

    spans.push(Span::raw("  "));
    spans.push(Span::styled(
        format!("{label} {filled}/{total}"),
        Style::default().fg(colors::TEXT),
    ));

    Line::from(spans)
}

fn selected_instance_lines(ctx: &RenderContext<'_, HeroSnapshot>) -> Vec<Line<'static>> {
    let mut rows = Vec::new();

    for result in ctx.data.instance_results.iter().take(3) {
        rows.push(selected_instance_line(result));
    }

    rows
}

fn selected_instance_line(result: &HeroInstanceResult) -> Line<'static> {
    let task_id = short_label(&result.task_id, 30);
    let status = short_label(&result.status, 12);

    Line::from(vec![
        Span::styled("• ", Style::default().fg(colors::MUTED)),
        Span::styled(task_id, Style::default().fg(colors::TEXT)),
        Span::raw("  "),
        Span::styled(status, status_style(&result.status)),
    ])
}

fn short_label(value: &str, max_chars: usize) -> String {
    let mut chars = value.chars();
    let mut short = String::new();

    for _ in 0..max_chars {
        if let Some(ch) = chars.next() {
            short.push(ch);
        } else {
            return short;
        }
    }

    if chars.next().is_some() {
        short.push_str("...");
    }

    short
}

fn status_style(status: &str) -> Style {
    let lower = status.to_ascii_lowercase();
    if lower.contains("pass") || lower.contains("success") {
        Style::default()
            .fg(colors::SUCCESS)
            .add_modifier(Modifier::BOLD)
    } else if lower.contains("fail") || lower.contains("error") {
        Style::default()
            .fg(colors::DANGER)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default()
            .fg(colors::TEXT)
            .add_modifier(Modifier::BOLD)
    }
}

fn style_for_slot(slot: usize, pulse: u128, color: ratatui::style::Color) -> Style {
    if slot as u128 == pulse {
        Style::default().fg(color).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(colors::TEXT)
    }
}

#[derive(Debug, Deserialize)]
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

#[derive(Debug, Deserialize)]
struct HeroInstanceResult {
    task_id: String,
    status: String,
}
