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

pub struct OperatorBriefV1 {
    hero: HeroSnapshot,
    header: HeaderPane,
    brief: BriefPane,
    signal: SignalPane,
    run_tape: RunTapePane,
    footer: FooterPane,
}

impl OperatorBriefV1 {
    pub fn new() -> Self {
        Self {
            hero: serde_json::from_str(HERO_JSON).expect("valid hero eval snapshot"),
            header: HeaderPane,
            brief: BriefPane,
            signal: SignalPane,
            run_tape: RunTapePane,
            footer: FooterPane,
        }
    }
}

impl Prototype for OperatorBriefV1 {
    fn name(&self) -> &'static str {
        "operator_brief_v1"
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
        self.brief.render_timed(frame, layout.brief, &ctx, elapsed);
        self.signal
            .render_timed(frame, layout.signal, &ctx, elapsed);
        self.run_tape
            .render_timed(frame, layout.run_tape, &ctx, elapsed);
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
            "brief" => self.brief.render_timed(frame, area, &ctx, elapsed),
            "signal" => self.signal.render_timed(frame, area, &ctx, elapsed),
            "run-tape" => self.run_tape.render_timed(frame, area, &ctx, elapsed),
            "footer" => self.footer.render_timed(frame, area, &ctx, elapsed),
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "unknown pane id: expected header, brief, signal, run-tape, footer",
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
    brief: Rect,
    signal: Rect,
    run_tape: Rect,
    footer: Rect,
}

impl PageLayout {
    fn new(inner: Rect) -> Self {
        let vertical = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Length(10),
                Constraint::Length(9),
                Constraint::Min(10),
                Constraint::Length(3),
            ])
            .split(inner);

        Self {
            header: vertical[0],
            brief: vertical[1],
            signal: vertical[2],
            run_tape: vertical[3],
            footer: vertical[4],
        }
    }

    fn pane_rect(&self, pane_id: &str) -> Option<Rect> {
        match pane_id {
            "header" => Some(self.header),
            "brief" => Some(self.brief),
            "signal" => Some(self.signal),
            "run-tape" => Some(self.run_tape),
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

        let widget = Paragraph::new(nav).block(
            Block::default()
                .borders(Borders::BOTTOM)
                .border_style(Style::default().fg(colors::BORDER)),
        );
        frame.render_widget(widget, area);
    }
}

impl TimedPane<HeroSnapshot> for HeaderPane {}

struct BriefPane;

impl Pane<HeroSnapshot> for BriefPane {
    fn render(&self, frame: &mut Frame, area: Rect, _ctx: &RenderContext<'_, HeroSnapshot>) {
        let rows = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(66), Constraint::Percentage(34)])
            .split(area);

        let lead = Text::from(vec![
            Line::from(vec![
                Span::styled(
                    "RUST-NATIVE CODE CONTEXT",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled("  //  SAN FRANCISCO", Style::default().fg(colors::MUTED)),
            ]),
            Line::raw(""),
            Line::from(vec![Span::styled(
                "Ploke turns a repository into a navigable code graph so an LLM can reason over structure instead of loose files, snippets, and guesswork.",
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD),
            )]),
            Line::raw(""),
            Line::from(vec![
                chip("rust parser"),
                Span::raw(" "),
                chip("code graph"),
                Span::raw(" "),
                chip("terminal workflows"),
                Span::raw(" "),
                chip("dual license"),
            ]),
        ]);

        let right = Text::from(vec![
            Line::from(vec![Span::styled(
                "CURRENT READOUT",
                Style::default().fg(colors::MUTED),
            )]),
            Line::raw(""),
            brief_stat("Repository state", "indexed as graph"),
            brief_stat("Interaction mode", "human + llm"),
            brief_stat("Commercial path", "contact us"),
            brief_stat("Open source path", "gpl-3.0"),
        ]);

        frame.render_widget(
            Paragraph::new(lead)
                .block(panel_block("Operator Brief"))
                .wrap(Wrap { trim: true }),
            rows[0],
        );
        frame.render_widget(
            Paragraph::new(right)
                .block(panel_block("Signal Tags"))
                .wrap(Wrap { trim: true }),
            rows[1],
        );
    }
}

impl TimedPane<HeroSnapshot> for BriefPane {}

struct SignalPane;

impl Pane<HeroSnapshot> for SignalPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for SignalPane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let segments = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Length(24),
                Constraint::Length(24),
                Constraint::Min(20),
            ])
            .split(area);

        frame.render_widget(
            Paragraph::new(Text::from(vec![
                Line::from(vec![Span::styled(
                    "Eval batch",
                    Style::default().fg(colors::MUTED),
                )]),
                Line::raw(""),
                Line::from(vec![Span::styled(
                    ctx.data.batch_id.clone(),
                    Style::default()
                        .fg(colors::TEXT)
                        .add_modifier(Modifier::BOLD),
                )]),
                Line::raw(""),
                Line::from(vec![Span::styled(
                    format!("{}/{}", ctx.data.selected_provider, ctx.data.selected_model),
                    Style::default().fg(colors::ACCENT),
                )]),
            ]))
            .block(panel_block("Probe")),
            segments[0],
        );

        frame.render_widget(
            Paragraph::new(Text::from(vec![
                Line::from(vec![Span::styled(
                    "Success rate",
                    Style::default().fg(colors::MUTED),
                )]),
                Line::raw(""),
                Line::from(vec![Span::styled(
                    format!("{:.1}%", ctx.data.success_rate() * 100.0),
                    Style::default()
                        .fg(colors::SUCCESS)
                        .add_modifier(Modifier::BOLD),
                )]),
                Line::raw(""),
                Line::from(vec![Span::styled(
                    format!(
                        "{} solved / {} failed",
                        ctx.data.instances_succeeded, ctx.data.instances_failed
                    ),
                    Style::default().fg(colors::TEXT),
                )]),
            ]))
            .block(panel_block("Score")),
            segments[1],
        );

        frame.render_widget(
            Paragraph::new(Text::from(vec![
                Line::from(vec![Span::styled(
                    "Success envelope",
                    Style::default()
                        .fg(colors::TEXT)
                        .add_modifier(Modifier::BOLD),
                )]),
                Line::raw(""),
                ratio_bar_line(
                    ctx.data.instances_succeeded,
                    ctx.data.instances_failed,
                    area.width.saturating_sub(60),
                    pulse_marker(elapsed),
                ),
                Line::raw(""),
                Line::from(vec![
                    status_chip("public github", colors::ACCENT),
                    Span::raw(" "),
                    status_chip("blog", colors::ACCENT),
                    Span::raw(" "),
                    status_chip("commercial license", colors::DANGER),
                ]),
            ]))
            .block(panel_block("Envelope"))
            .wrap(Wrap { trim: true }),
            segments[2],
        );
    }
}

struct RunTapePane;

impl Pane<HeroSnapshot> for RunTapePane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        let rows = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(58), Constraint::Percentage(42)])
            .split(area);

        let left_lines = vec![
            Line::from(vec![
                Span::styled(
                    "Why it matters",
                    Style::default()
                        .fg(colors::TEXT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    "  //  less repo drift, more grounded actions",
                    Style::default().fg(colors::MUTED),
                ),
            ]),
            Line::raw(""),
            tape_line(
                "01",
                "native parsing keeps repo structure intact for the model",
            ),
            tape_line(
                "02",
                "terminal-centric workflows stay fast enough for real engineering use",
            ),
            tape_line(
                "03",
                "the same system supports open source usage and commercial deployment",
            ),
            Line::raw(""),
            Line::from(vec![
                Span::styled("Next:", Style::default().fg(colors::ACCENT)),
                Span::styled(
                    " inspect github, read the blog, or contact us about business licensing.",
                    Style::default().fg(colors::TEXT),
                ),
            ]),
        ];

        let right_lines: Vec<Line<'static>> = ctx
            .data
            .instance_results
            .iter()
            .take(8)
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
            Paragraph::new(Text::from(left_lines))
                .block(panel_block("Briefing Tape"))
                .wrap(Wrap { trim: true }),
            rows[0],
        );
        frame.render_widget(
            Paragraph::new(Text::from(right_lines))
                .block(panel_block("Observed Runs"))
                .wrap(Wrap { trim: true }),
            rows[1],
        );
    }
}

impl TimedPane<HeroSnapshot> for RunTapePane {}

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
                "Contact",
                Style::default()
                    .fg(colors::ACCENT)
                    .add_modifier(Modifier::UNDERLINED),
            ),
            Span::raw("  "),
            Span::styled(
                "GPL-3.0 + Business License",
                Style::default().fg(colors::MUTED),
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

fn brief_stat(label: &'static str, value: &'static str) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{label:>16} "), Style::default().fg(colors::MUTED)),
        Span::styled(value, Style::default().fg(colors::TEXT)),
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

fn status_chip(label: &'static str, color: ratatui::style::Color) -> Span<'static> {
    Span::styled(
        format!(" {label} "),
        Style::default()
            .fg(colors::BG)
            .bg(color)
            .add_modifier(Modifier::BOLD),
    )
}

fn tape_line(index: &'static str, text: &'static str) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{index}> "), Style::default().fg(colors::ACCENT)),
        Span::styled(text, Style::default().fg(colors::TEXT)),
    ])
}

fn ratio_bar_line(successes: u64, failures: u64, width: u16, marker: char) -> Line<'static> {
    let total = successes + failures;
    let cell_width = width.clamp(12, 34) as u64;
    let success_cells = if total == 0 {
        0
    } else {
        (successes * cell_width + total / 2) / total
    };

    let mut spans = Vec::with_capacity(cell_width as usize + 3);
    for index in 0..cell_width {
        let is_success = index < success_cells;
        let symbol = if index == cell_width / 2 {
            marker
        } else {
            '█'
        };
        spans.push(Span::styled(
            symbol.to_string(),
            Style::default().fg(if is_success {
                colors::SUCCESS
            } else {
                colors::DANGER
            }),
        ));
    }

    spans.push(Span::raw("  "));
    spans.push(Span::styled(
        format!("{successes}/{}", successes + failures),
        Style::default()
            .fg(colors::TEXT)
            .add_modifier(Modifier::BOLD),
    ));
    Line::from(spans)
}

fn pulse_marker(elapsed: Duration) -> char {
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
