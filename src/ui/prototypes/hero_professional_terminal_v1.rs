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

pub struct HeroProfessionalTerminalV1 {
    hero: HeroSnapshot,
    header: HeaderPane,
    claim: ClaimPane,
    proof: ProofPane,
    footer: FooterPane,
}

impl HeroProfessionalTerminalV1 {
    pub fn new() -> Self {
        Self {
            hero: serde_json::from_str(HERO_JSON).expect("valid hero eval snapshot"),
            header: HeaderPane,
            claim: ClaimPane,
            proof: ProofPane,
            footer: FooterPane,
        }
    }
}

impl Prototype for HeroProfessionalTerminalV1 {
    fn name(&self) -> &'static str {
        "hero_professional_terminal_v1"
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
            "proof" => self.proof.render_timed(frame, area, &ctx, elapsed),
            "footer" => self.footer.render_timed(frame, area, &ctx, elapsed),
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "unknown pane id: expected header, claim, proof, footer",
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
    proof: Rect,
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
            .constraints([Constraint::Percentage(57), Constraint::Percentage(43)])
            .split(vertical[1]);

        Self {
            header: vertical[0],
            claim: body[0],
            proof: body[1],
            footer: vertical[2],
        }
    }

    fn pane_rect(&self, pane_id: &str) -> Option<Rect> {
        match pane_id {
            "header" => Some(self.header),
            "claim" => Some(self.claim),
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
        _ctx: &RenderContext<'_, HeroSnapshot>,
        _elapsed: Duration,
    ) {
        let claim = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(11), Constraint::Min(8)])
            .split(area);

        let body = Text::from(vec![
            Line::from(vec![
                Span::styled(
                    "PLOKE",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    "  //  structural context for terminal-native collaboration",
                    Style::default().fg(colors::MUTED),
                ),
            ]),
            Line::raw(""),
            Line::from(vec![Span::styled(
                "A Rust and WebAssembly website for the code graph parser that gives an LLM the right repository context before it has to guess.",
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD),
            )]),
            Line::raw(""),
            bullet(
                "Native parsing turns repository text into a navigable code graph, not loose snippets.",
            ),
            bullet("Eval snapshots stay visible so the proof is part of the first impression."),
            bullet("The interface stays terminal-centric without becoming a literal shell."),
        ]);

        let example = Text::from(vec![
            Line::from(vec![
                Span::styled(
                    "Mini example",
                    Style::default()
                        .fg(colors::TEXT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    "  //  raw grep vs graph neighborhood",
                    Style::default().fg(colors::MUTED),
                ),
            ]),
            Line::raw(""),
            Line::from(vec![
                Span::styled("raw grep", Style::default().fg(colors::MUTED)),
                Span::raw("   src/**/*.rs  \"parse\"  42 matches"),
            ]),
            Line::from(vec![
                Span::styled("graph", Style::default().fg(colors::ACCENT)),
                Span::raw("      parser.rs -> tokenizer.rs -> tests"),
            ]),
            Line::from(vec![
                Span::styled("result", Style::default().fg(colors::MUTED)),
                Span::raw("   fewer files, stronger context, less guesswork"),
            ]),
            Line::from(vec![
                Span::styled("why", Style::default().fg(colors::MUTED)),
                Span::raw("     fewer hops for the model and fewer surprises for the user"),
            ]),
            Line::raw(""),
            Line::from(vec![
                chip("Rust-first"),
                Span::raw(" "),
                chip("terminal aesthetic"),
                Span::raw(" "),
                chip("dual licensed"),
            ]),
        ]);

        frame.render_widget(
            Paragraph::new(body)
                .block(panel_block("What Ploke Is"))
                .wrap(Wrap { trim: true }),
            claim[0],
        );
        frame.render_widget(
            Paragraph::new(example)
                .block(panel_block("Concrete Example"))
                .wrap(Wrap { trim: true }),
            claim[1],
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
        let proof = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(11),
                Constraint::Length(9),
                Constraint::Min(7),
            ])
            .split(area);

        let graph = Text::from(graph_lines(ctx, elapsed));
        let summary = Text::from(vec![
            Line::from(vec![
                Span::styled(
                    "Eval proof",
                    Style::default()
                        .fg(colors::TEXT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    "  //  derived from the latest public snapshot",
                    Style::default().fg(colors::MUTED),
                ),
            ]),
            Line::raw(""),
            stat_row("batch", &ctx.data.batch_id),
            stat_row(
                "model",
                &format!("{}/{}", ctx.data.selected_provider, ctx.data.selected_model),
            ),
            stat_row("attempted", &ctx.data.instances_attempted.to_string()),
            stat_row(
                "success",
                &format!("{:.1}%", ctx.data.success_rate() * 100.0),
            ),
            stat_row(
                "instances",
                &format!(
                    "{} pass / {} fail / {} total",
                    ctx.data.instances_succeeded,
                    ctx.data.instances_failed,
                    ctx.data.instances_total
                ),
            ),
            Line::raw(""),
            split_row(
                ctx.data.instances_succeeded,
                ctx.data.instances_failed,
                proof[1].width.saturating_sub(20),
            ),
        ]);
        let selected = Text::from(selected_instances(ctx));

        frame.render_widget(
            Paragraph::new(graph)
                .block(panel_block("Graph Artifact"))
                .wrap(Wrap { trim: true }),
            proof[0],
        );
        frame.render_widget(
            Paragraph::new(summary)
                .block(panel_block("Eval Metric"))
                .wrap(Wrap { trim: true }),
            proof[1],
        );
        frame.render_widget(
            Paragraph::new(selected)
                .block(panel_block("Selected Instances"))
                .wrap(Wrap { trim: true }),
            proof[2],
        );
    }
}

struct FooterPane;

impl Pane<HeroSnapshot> for FooterPane {
    fn render(&self, frame: &mut Frame, area: Rect, _ctx: &RenderContext<'_, HeroSnapshot>) {
        let footer = Line::from(vec![
            link("GitHub"),
            Span::raw("  "),
            link("Blog"),
            Span::raw("  "),
            link("License"),
            Span::raw("  "),
            link("Contact"),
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

fn graph_lines(ctx: &RenderContext<'_, HeroSnapshot>, elapsed: Duration) -> Vec<Line<'static>> {
    let phase = (elapsed.as_millis() / 1200) % 3;
    let success = ctx.data.instances_succeeded;
    let failed = ctx.data.instances_failed;
    let stage = match phase {
        0 => "parse repo -> build graph",
        1 => "select neighborhood -> attach proof",
        _ => "pass/fail split -> grounded answer",
    };

    vec![
        Line::from(vec![
            Span::styled("repo", Style::default().fg(colors::TEXT)),
            Span::raw(" ──parse──▶ "),
            Span::styled("code graph", Style::default().fg(colors::ACCENT)),
            Span::raw(" ──context──▶ "),
            Span::styled("model", Style::default().fg(colors::TEXT)),
        ]),
        Line::from(vec![Span::raw("   │            │                │")]),
        Line::from(vec![
            Span::styled(" parser.rs", Style::default().fg(colors::MUTED)),
            Span::raw("      tokenizer.rs      tests"),
        ]),
        Line::raw(""),
        Line::from(vec![
            Span::styled("stage:", Style::default().fg(colors::ACCENT)),
            Span::raw(" "),
            Span::styled(stage, Style::default().fg(colors::TEXT)),
        ]),
        Line::raw(""),
        Line::from(vec![
            Span::styled("eval:", Style::default().fg(colors::MUTED)),
            Span::raw(" pass "),
            Span::styled(
                success.to_string(),
                Style::default()
                    .fg(colors::SUCCESS)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("  fail "),
            Span::styled(
                failed.to_string(),
                Style::default()
                    .fg(colors::DANGER)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
    ]
}

fn stat_row(label: &'static str, value: &str) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{label:>10} "), Style::default().fg(colors::MUTED)),
        Span::styled(value.to_owned(), Style::default().fg(colors::TEXT)),
    ])
}

fn bullet(text: &'static str) -> Line<'static> {
    Line::from(vec![
        Span::styled("■ ", Style::default().fg(colors::ACCENT)),
        Span::styled(text, Style::default().fg(colors::TEXT)),
    ])
}

fn chip(label: &'static str) -> Span<'static> {
    Span::styled(
        format!(" {label} "),
        Style::default()
            .fg(colors::BG)
            .bg(colors::ACCENT)
            .add_modifier(Modifier::BOLD),
    )
}

fn link(label: &'static str) -> Span<'static> {
    Span::styled(
        format!(" {label} "),
        Style::default()
            .fg(colors::ACCENT)
            .add_modifier(Modifier::UNDERLINED),
    )
}

fn split_row(success: u64, failure: u64, width: u16) -> Line<'static> {
    let width = width.max(14) as usize;
    let total = success + failure;
    let filled = if total == 0 {
        0
    } else {
        ((success as usize) * width) / total as usize
    };
    let failed_cells = width.saturating_sub(filled);

    let mut spans = Vec::with_capacity(width + 8);
    spans.push(Span::styled(
        "eval split ",
        Style::default().fg(colors::MUTED),
    ));
    spans.push(Span::styled(
        "pass ",
        Style::default()
            .fg(colors::SUCCESS)
            .add_modifier(Modifier::BOLD),
    ));
    spans.extend(
        std::iter::repeat(Span::styled("█", Style::default().fg(colors::SUCCESS))).take(filled),
    );
    spans.push(Span::styled(
        " fail ",
        Style::default()
            .fg(colors::DANGER)
            .add_modifier(Modifier::BOLD),
    ));
    spans.extend(
        std::iter::repeat(Span::styled("█", Style::default().fg(colors::DANGER)))
            .take(failed_cells),
    );

    Line::from(spans)
}

#[derive(Debug, Deserialize)]
struct HeroSnapshot {
    batch_id: String,
    instances_attempted: u64,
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

fn selected_instances(ctx: &RenderContext<'_, HeroSnapshot>) -> Vec<Line<'static>> {
    let mut lines = vec![
        Line::from(vec![
            Span::styled(
                "Selected rows",
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "  //  concrete eval outcomes from the snapshot",
                Style::default().fg(colors::MUTED),
            ),
        ]),
        Line::raw(""),
    ];

    let mut completed = 0;
    let mut failed = 0;

    for result in &ctx.data.instance_results {
        let include = match result.status.as_str() {
            "completed" if completed < 2 => {
                completed += 1;
                true
            }
            "failed" if failed < 2 => {
                failed += 1;
                true
            }
            _ => false,
        };

        if !include {
            continue;
        }

        let status_style = if result.status == "completed" {
            Style::default().fg(colors::SUCCESS)
        } else {
            Style::default().fg(colors::DANGER)
        };

        let note = if result.status == "completed" {
            "grounded".to_owned()
        } else {
            result
                .error
                .as_deref()
                .map(|error| {
                    if error.contains("indexing_completed") {
                        "indexing timeout".to_owned()
                    } else {
                        error.to_owned()
                    }
                })
                .unwrap_or_else(|| "failed".to_owned())
        };

        lines.push(Line::from(vec![
            Span::styled("• ", Style::default().fg(colors::ACCENT)),
            Span::styled(result.task_id.clone(), Style::default().fg(colors::TEXT)),
            Span::raw("  "),
            Span::styled(note, status_style.add_modifier(Modifier::BOLD)),
        ]));
    }

    lines
}

#[derive(Debug, Deserialize)]
struct HeroInstanceResult {
    task_id: String,
    status: String,
    #[serde(default)]
    error: Option<String>,
}
